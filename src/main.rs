#![no_std]
#![no_main]

use core::fmt::{self, Write as _};
use embassy_executor::Spawner;
use embassy_stm32::adc::{Adc, AdcChannel, AdcConfig, Exten, SampleTime};
use embassy_stm32::gpio::{Level, Output, OutputType, Speed};
use embassy_stm32::time::Hertz;
use embassy_stm32::timer::Ch2;
use embassy_stm32::timer::low_level::{CountingMode, MasterMode, RoundTo, Timer as HardwareTimer};
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_stm32::usart::{Config as UsartConfig, DataBits, Parity, StopBits, Uart};
use embassy_time::{Duration, Timer};
use panic_probe as _;

embassy_stm32::bind_interrupts!(struct Irqs {
    DMA1_CHANNEL1 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::DMA1_CH1>;
    DMA1_CHANNEL2 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::DMA1_CH2>;
});

// 参考CプロジェクトのUSART2と同じ速度。広く使われる設定なので端末側でも選びやすい。
const DEBUG_UART_BAUDRATE: u32 = 115_200;
const ADC_SAMPLE_TIME: SampleTime = SampleTime::CYCLES12_5;
const ADC1_CHANNEL_COUNT: usize = 2;
const ADC2_CHANNEL_COUNT: usize = 6;
const ADC_DMA_BUFFER_SCAN_COUNT: usize = 8;
const BUZZER_TEST_FREQUENCY_HZ: u32 = 440;

// STM32G431のRCCレジスターとTIM7レジスターのベースアドレス。
const RCC_BASE: usize = 0x40021000;
const APB1ENR1_OFFSET: usize = 0x58;
const TIM7_BASE: usize = 0x40001400;
const GPIOB_BASE: usize = 0x48000400;

// TIM7レジスター。割り込み周期やカウンターを直接設定する。
const TIM7_CR1: usize = TIM7_BASE + 0x00;
const TIM7_DIER: usize = TIM7_BASE + 0x0c;
const TIM7_SR: usize = TIM7_BASE + 0x10;
const TIM7_EGR: usize = TIM7_BASE + 0x14;
const TIM7_CNT: usize = TIM7_BASE + 0x24;
const TIM7_PSC: usize = TIM7_BASE + 0x28;
const TIM7_ARR: usize = TIM7_BASE + 0x2c;

// PB8の出力値と、Set/Resetを同時に指定できるBSRRレジスター。
const GPIOB_ODR: usize = GPIOB_BASE + 0x14;
const GPIOB_BSRR: usize = GPIOB_BASE + 0x18;

// Cortex-M4のNVICレジスター。TIM7は割り込み番号55。
const NVIC_ISER1: usize = 0xe000e104;
const TIM7_IRQ_NUMBER: u32 = 55;

struct UartWriter<'a, 'd>(&'a mut Uart<'d, embassy_stm32::mode::Blocking>);

impl fmt::Write for UartWriter<'_, '_> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0
            .blocking_write(text.as_bytes())
            .map_err(|_| fmt::Error)
    }
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // 過去のCプロジェクトと同じHSI + PLL構成を選ぶ。
    // 16MHz / 4 * 85 / 2 = 170MHz。
    let mut config = embassy_stm32::Config::default();
    config.rcc.hsi = true;
    config.rcc.sys = embassy_stm32::rcc::Sysclk::PLL1_R;
    config.rcc.pll = Some(embassy_stm32::rcc::Pll {
        source: embassy_stm32::rcc::PllSource::HSI,
        prediv: embassy_stm32::rcc::PllPreDiv::DIV4,
        mul: embassy_stm32::rcc::PllMul::MUL85,
        divp: None,
        divq: None,
        divr: Some(embassy_stm32::rcc::PllRDiv::DIV2),
    });
    config.rcc.boost = true;
    // ADC1/2のカーネルクロックをSYSCLKにする。
    // Embassyの既定値は未選択なので、指定しないとAdc::newで停止する。
    config.rcc.mux.adc12sel = embassy_stm32::rcc::mux::Adcsel::SYS;

    let p = embassy_stm32::init(config);
    // D13/PB8を出力に設定する。初期値はLow。
    let _led = Output::new(p.PB8, Level::Low, Speed::Low);

    // 参考C実装と同じ8N1。開始1 + データ8 + パリティ0 + 停止1 bitで1文字を送る。
    // この値は一般的なUART端末設定で、接続先の端末も同じ形式に合わせる。
    let mut uart_config = UsartConfig::default();
    uart_config.baudrate = DEBUG_UART_BAUDRATE;
    uart_config.data_bits = DataBits::DataBits8;
    uart_config.parity = Parity::ParityNone;
    uart_config.stop_bits = StopBits::STOP1;

    // USART2はPA3=RX、PA2=TX。VCPから見るとMCUのTX(PA2)が受信線になる。
    let mut debug_uart = Uart::new_blocking(p.USART2, p.PA3, p.PA2, uart_config)
        .expect("USART2の初期化に失敗しました");

    // core::fmt::Writeはno_stdでも使える。write!の出力先をUARTラッパーにする。
    let mut debug_writer = UartWriter(&mut debug_uart);
    write!(
        &mut debug_writer,
        "USART2 debug UART ready: {} baud, 8N1\r\n",
        DEBUG_UART_BAUDRATE
    )
    .expect("USART2へのフォーマット付き送信に失敗しました");
    drop(debug_writer);

    // ブザーはPA4 (TIM3_CH2)。SimplePwmにピンを渡すことで、
    // タイマーの出力チャネルとGPIOの代替機能設定をまとめて行う。
    // モーターPWM (PB4/PB5) ではなくブザーを使い、テスト中の車輪駆動を避ける。
    let buzzer_pin =
        PwmPin::<embassy_stm32::peripherals::TIM3, Ch2>::new(p.PA4, OutputType::PushPull);
    let mut buzzer_timer = SimplePwm::new(
        p.TIM3,
        None,
        Some(buzzer_pin),
        None,
        None,
        Hertz::hz(BUZZER_TEST_FREQUENCY_HZ),
        CountingMode::EdgeAlignedUp,
    );
    let mut buzzer_pwm = buzzer_timer.ch2();
    buzzer_pwm.set_duty_cycle_fully_off();
    buzzer_pwm.enable();

    // ADC初期化より先に一度鳴らす。
    buzzer_pwm.set_duty_cycle_percent(50);
    Timer::after(Duration::from_millis(100)).await;
    buzzer_pwm.set_duty_cycle_fully_off();
    {
        let mut writer = UartWriter(&mut debug_uart);
        write!(
            &mut writer,
            "PWM test complete; initializing battery ADC\r\n"
        )
        .expect("USART2へのPWM試験結果の送信に失敗しました");
    }

    // 参考Cプロジェクトと同じADC1の順番: PF0/IN10、PB0/IN15。
    // 循環DMAの保持数は表示周期より短いが、複数スキャン分持たせて読み出し猶予を作る。
    let mut adc1_dma_storage = [0u16; ADC1_CHANNEL_COUNT * ADC_DMA_BUFFER_SCAN_COUNT];
    let mut adc1 = Adc::new(p.ADC1, AdcConfig::default()).into_ring_buffered(
        p.DMA1_CH1,
        &mut adc1_dma_storage,
        Irqs,
        [
            (p.PF0.degrade_adc(), ADC_SAMPLE_TIME),
            (p.PB0.degrade_adc(), ADC_SAMPLE_TIME),
        ]
        .into_iter(),
        embassy_stm32::triggers::TIM6_TRGO,
        Exten::RISING_EDGE,
    );

    // ADC2の順番はC側のDMA配列に対応する:
    // PA0/IN1, PA1/IN2, PA6/IN3, PA7/IN4, PF1/IN10, PA5/IN13。
    let mut adc2_dma_storage = [0u16; ADC2_CHANNEL_COUNT * ADC_DMA_BUFFER_SCAN_COUNT];
    let mut adc2 = Adc::new(p.ADC2, AdcConfig::default()).into_ring_buffered(
        p.DMA1_CH2,
        &mut adc2_dma_storage,
        Irqs,
        [
            (p.PA0.degrade_adc(), ADC_SAMPLE_TIME),
            (p.PA1.degrade_adc(), ADC_SAMPLE_TIME),
            (p.PA6.degrade_adc(), ADC_SAMPLE_TIME),
            (p.PA7.degrade_adc(), ADC_SAMPLE_TIME),
            (p.PF1.degrade_adc(), SampleTime::CYCLES2_5),
            (p.PA5.degrade_adc(), ADC_SAMPLE_TIME),
        ]
        .into_iter(),
        embassy_stm32::triggers::TIM6_TRGO,
        Exten::RISING_EDGE,
    );

    // C側のTIM6と同じく、1kHzの更新イベントをADC1/ADC2の外部トリガーにする。
    let adc_trigger_timer = HardwareTimer::new(p.TIM6);
    adc_trigger_timer.set_frequency(Hertz::khz(1), RoundTo::Slower);
    // TIM6はBasic Timerのため、Embassyの一般タイマー向け設定メソッドではなく
    // CR2.MMSへUpdate eventを選択する。
    adc_trigger_timer
        .regs_basic()
        .cr2()
        .modify(|register| register.set_mms(MasterMode::UPDATE));

    {
        let mut writer = UartWriter(&mut debug_uart);
        write!(&mut writer, "ADC1/ADC2 DMA initialized\r\n")
            .expect("USART2へのADC初期化状態の送信に失敗しました");
    }

    unsafe {
        // TIM7へクロックを供給する。APB1ENR1のTIM7ENビットを立てる。
        let rcc_apb1enr1 = (RCC_BASE + APB1ENR1_OFFSET) as *mut u32;
        rcc_apb1enr1.write_volatile(rcc_apb1enr1.read_volatile() | (1 << 5));

        // 更新割り込みに必要なTIM7レジスターへのポインター。
        let tim_cr1 = TIM7_CR1 as *mut u32;
        let tim_dier = TIM7_DIER as *mut u32;
        let tim_sr = TIM7_SR as *mut u32;
        let tim_egr = TIM7_EGR as *mut u32;
        let tim_cnt = TIM7_CNT as *mut u32;
        let tim_psc = TIM7_PSC as *mut u32;
        let tim_arr = TIM7_ARR as *mut u32;

        // TIM7を停止し、カウンターをリセットした後に設定する。
        tim_cr1.write_volatile(0);

        // 170MHzを170分周して1MHzにする。
        tim_psc.write_volatile(169);

        // 1MHzを500カウントで更新するため、500usごとの割り込みになる。
        tim_arr.write_volatile(499);
        tim_cnt.write_volatile(0);

        // 設定値をカウンターへ反映し、古い更新フラグをクリアする。
        tim_egr.write_volatile(1);
        tim_sr.write_volatile(0);

        // TIM7の更新割り込み(UIE)を有効にする。
        tim_dier.write_volatile(1);

        // 割り込み番号55はNVIC_ISER1の23番ビット。
        let nvic_iser1 = NVIC_ISER1 as *mut u32;
        nvic_iser1.write_volatile(nvic_iser1.read_volatile() | (1 << (TIM7_IRQ_NUMBER - 32)));

        // TIM7のカウンター動作を開始する。
        tim_cr1.write_volatile(1);
    }

    // DMAを先に起動し、その後TIM6を開始する。
    // これにより最初のトリガーからADC結果を取りこぼさない。
    adc1.start();
    adc2.start();
    adc_trigger_timer.start();
    Timer::after(Duration::from_millis(10)).await;
    {
        let mut writer = UartWriter(&mut debug_uart);
        write!(
            &mut writer,
            "ADC DMA sampling started: TIM6 TRGO, 1 kHz\r\n"
        )
        .expect("USART2へのADC稼働状態の送信に失敗しました");
    }

    // 1秒ごとに最新のADCスキャン値を表示する。待機中はExecutorが他の処理を実行できる。
    let mut cnt = 0;
    let mut adc1_latest = [0u16; ADC1_CHANNEL_COUNT];
    let mut adc2_latest = [0u16; ADC2_CHANNEL_COUNT];
    loop {
        // 前回読み出しから1秒経つとリングバッファの容量を超えるため、
        // 古いサンプルを捨てて読み取り位置を現在に合わせてから、新しいスキャンを待つ。
        adc1.clear();
        adc2.clear();
        Timer::after(Duration::from_millis(2)).await;

        // 1秒ごとに、循環DMAバッファから最新のスキャン1回分を取り出す。
        let adc1_count = adc1.read_latest(&mut adc1_latest);
        let adc2_count = adc2.read_latest(&mut adc2_latest);
        let mut writer = UartWriter(&mut debug_uart);
        if adc1_count != ADC1_CHANNEL_COUNT || adc2_count != ADC2_CHANNEL_COUNT {
            write!(
                &mut writer,
                "ADC DMA data incomplete: ADC1={} ADC2={}\r\n",
                adc1_count, adc2_count
            )
            .expect("USART2へのADC DMAエラー表示に失敗しました");
        } else {
            // 参照battery_const.cの校正値: V = raw * 0.002426 + 0.167。
            // 整数演算でmVにし、no_std環境でも小数3桁まで表示できる。
            let battery_raw = adc1_latest[1];
            let battery_mv = u32::from(battery_raw) * 2426 / 1000 + 167;
            write!(
                &mut writer,
                "cnt={}, marker_R_goal={}, battery={}.{:03} V (raw={}); \
                 line_RR={}, line_RC={}, line_LC={}, line_LL={}, marker_L_corner={}, uisw={}\r\n",
                cnt,
                adc1_latest[0],
                battery_mv / 1000,
                battery_mv % 1000,
                battery_raw,
                adc2_latest[0],
                adc2_latest[1],
                adc2_latest[2],
                adc2_latest[3],
                adc2_latest[4],
                adc2_latest[5]
            )
            .expect("USART2へのADC DMAデータ送信に失敗しました");
        }
        drop(writer);

        // ブザーSACのテストと同様に、PWM出力を鳴動時間だけ有効にしてから停止する。
        // 50% dutyは周期の半分をHighにする設定で、440Hzは基準音として聞き取りやすい。
        buzzer_pwm.set_duty_cycle_percent(50);
        Timer::after(Duration::from_millis(100)).await;
        buzzer_pwm.set_duty_cycle_fully_off();
        Timer::after(Duration::from_millis(900)).await;

        cnt += 1;
    }
}

// TIM7の割り込みベクトル。割り込みごとにPB8の出力を反転する。
#[unsafe(no_mangle)]
unsafe extern "C" fn TIM7() {
    unsafe {
        let tim_sr = TIM7_SR as *mut u32;

        // UIFが立っている場合はTIM7の更新割り込みである。
        if tim_sr.read_volatile() & 1 != 0 {
            // 割り込みを再発火させないため、更新フラグをクリアする。
            tim_sr.write_volatile(0);

            let gpio_odr = GPIOB_ODR as *mut u32;
            let gpio_bsrr = GPIOB_BSRR as *mut u32;

            // ODRで現在のPB8状態を読み、反対側へBSRRで切り替える。
            if gpio_odr.read_volatile() & (1 << 8) != 0 {
                // BR8ビットを立ててPB8をLowにする。
                gpio_bsrr.write_volatile(1 << 24);
            } else {
                // BS8ビットを立ててPB8をHighにする。
                gpio_bsrr.write_volatile(1 << 8);
            }
        }
    }
}
