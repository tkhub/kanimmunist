#![no_std]
#![no_main]

use core::fmt::Write;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, OutputType, Speed};
use embassy_stm32::usart::{Config as UartConfig, UartTx};
use embassy_stm32::adc::{Adc, SampleTime};
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_stm32::timer::qei::Qei;
use embassy_stm32::time::Hertz;
use embassy_time::{Duration, Timer};
use panic_probe as _;
mod motor;
use motor::Motor;
mod encoder;
use encoder::Encoder;
mod wheel;
use wheel::Wheel;

struct TxBuf {
    buf: [u8; 128],
    len: usize,
}
impl core::fmt::Write for TxBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        // ① 書き込み後の長さを計算
        let new_len= self.len + s.len();
        
        // ② バッファ容量を超える場合はエラーを返す
        if self.buf.len() < new_len{
            return Err(core::fmt::Error);
        }

        // ③ バッファの末尾に文字列をコピー
        self.buf[self.len..new_len].copy_from_slice(s.as_bytes());

        // ④ 使用済みバイト数を更新
        self.len = new_len;

        // ⑤ 成功を返す
        Ok(())
    }
}

#[derive(Debug)]
enum SwitchState {
    Released,
    Sw1,
    Sw2,
    Both,
    Invalid,
}

// ラインセンサ・マーカのデバッグに不要なためコメントアウト
// const BATTERY_ADC_GAIN: f32 = 0.002426;
// const BATTERY_ADC_OFFSET: f32 = 0.0;

// エンコーダのデバッグに不要なためコメントアウト
// struct MarkerRaw {
//     left: u16,
//     right: u16,
// }



#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut config = embassy_stm32::Config::default();
    config.rcc.hsi = true;
    config.rcc.sys = embassy_stm32::rcc::Sysclk::PLL1_R;
    config.rcc.pll = Some(embassy_stm32::rcc::Pll{
        source: embassy_stm32::rcc::PllSource::HSI,
        prediv: embassy_stm32::rcc::PllPreDiv::DIV4,
        mul: embassy_stm32::rcc::PllMul::MUL85,
        divp: None,
        divq: None,
        divr: Some(embassy_stm32::rcc::PllRDiv::DIV2),
    });
    config.rcc.boost = true;
    config.rcc.mux.adc12sel = embassy_stm32::rcc::mux::Adcsel::SYS;
    
    let p = embassy_stm32::init(config);
    let mut led = Output::new(p.PB8, Level::Low, Speed::Low);
    let tx_result = UartTx::new_blocking(
        p.USART2,
        p.PA2,
        // defaultは115200bps, 8N1のため明示しない
        UartConfig::default(),
    );
    let mut tx = tx_result.expect("USART initialization failed...");
    tx.blocking_write(b"Hello, Rust!\r\n").expect("USART2 write failed...");

    let mut adc2 = Adc::new(p.ADC2, Default::default());
    let mut sw_pin = p.PA5;
    // ラインセンサ・マーカのデバッグに不要なためコメントアウト
    // let mut adc1 = Adc::new(p.ADC1, Default::default());
    // let mut battery_pin = p.PB0;

    // エンコーダのデバッグに不要なためコメントアウト
    // let mut line_ll_pin = p.PA7;
    // let mut line_lc_pin = p.PA6;
    // let mut line_rc_pin = p.PA1;
    // let mut line_rr_pin = p.PA0;

    // let mut adc1 = Adc::new(p.ADC1, Default::default());
    // let mut left_pin = p.PF0;
    // let mut right_pin = p.PF1;

    let motor_l_dir = Output::new(
        p.PA10,
        Level::Low,
        Speed::Low,
    );
    let motor_r_dir = Output::new(
        p.PB6,
        Level::Low,
        Speed::Low,
    );
    let motor_l_pin = PwmPin::new(
        p.PB4,
        OutputType::PushPull,
    );
    let motor_r_pin = PwmPin::new(
        p.PB5,
        OutputType::PushPull,
    );
    let motor_l_pwm = SimplePwm::new(
        p.TIM16,
        Some(motor_l_pin),
        None,
        None,
        None,
        Hertz(20_000),
        Default::default(),
    );
    let mut left = Motor::new(
        motor_l_dir,
        motor_l_pwm,
        Level::High
    );
    left.stop();

    let motor_r_pwm = SimplePwm::new(
        p.TIM17,
        Some(motor_r_pin),
        None,
        None,
        None,
        Hertz(20_000),
        Default::default(),
    );
    let mut right = Motor::new(
        motor_r_dir,
        motor_r_pwm,
        Level::Low
    );
    right.stop();
    left.enable();
    right.enable();

    let buzzer_pin = PwmPin::new(p.PA4, OutputType::PushPull);
    let mut buzzer_pwm_timer = SimplePwm::new(
        p.TIM3,
        None,
        Some(buzzer_pin),
        None,
        None,
        Hertz(1000),
        Default::default(),
    );
    let tones: [(u32, u8, u64); _] = [
        (1000, 50, 100),
        (2000, 50, 100),
    ];

    for (i, (freq, duty, duration)) in tones.into_iter().enumerate() {
        // 音と音の間の待ち時間
        if i > 0 {
            Timer::after(Duration::from_millis(100)).await;
        }
        buzzer_pwm_timer.set_frequency(Hertz(freq));
        let mut buzzer = buzzer_pwm_timer.ch2();
        buzzer.set_duty_cycle_percent(duty);
        buzzer.enable();
        Timer::after(Duration::from_millis(duration)).await;
        buzzer.disable();
    }

    let encoder_l = Qei::new(
        p.TIM1,
        p.PA8,
        p.PA9,
        Default::default(),
    );

    let encoder_r = Qei::new(
        p.TIM4,
        p.PA11,
        p.PA12,
        Default::default(),
    );

    let mut count : u16 = 0;
    // Usage Message
    {
        let mut tbf = TxBuf {
            buf: [0; 128],
            len: 0,
        };
        write!(tbf, "[motor test 2] wait for sw1").expect("String is over length...");
        tx.blocking_write(&tbf.buf[..tbf.len]).expect("USART2 write failed...");
    }
    // wait for SW1 Release
    loop {
        let rawsw = adc2.blocking_read(
            &mut sw_pin,
            SampleTime::CYCLES12_5,
        );
        let swst = classify_switch(rawsw);
        if matches!(swst, SwitchState::Released) {
            break;
        }
        Timer::after(Duration::from_millis(10)).await;
    }
    // wait SW1 Push
    loop {
        let mut tbf = TxBuf {
            buf: [0; 128],
            len: 0,
        };
        let rawsw = adc2.blocking_read(
            &mut sw_pin,
            SampleTime::CYCLES12_5,
        );
        let swst = classify_switch(rawsw);
        if matches!(swst, SwitchState::Sw1) {
            write!(tbf, "\r\n[motor test 2] SW1 is ON. Start Motor!\r\n",).expect("String is over length...");
            tx.blocking_write(&tbf.buf[..tbf.len]).expect("USART2 write failed...");
            break;
        }
        Timer::after(Duration::from_millis(10)).await;
        if count <= 49 {
            count += 1;
        }
        else {
            count = 0;
            write!(tbf, ".",).expect("String is over length...");
            tx.blocking_write(&tbf.buf[..tbf.len]).expect("USART2 write failed...");
        }
    }
    let left_enc = Encoder::new(encoder_l);
    let right_enc = Encoder::new(encoder_r);
    let mut left_wheel = Wheel::new(
        left,
        left_enc,
    );
    let mut right_wheel = Wheel::new(
        right,
        right_enc,
    );
    {
        right_wheel.drive(0.1);
        Timer::after(Duration::from_millis(500)).await;
        right_wheel.stop();
    }
    let mut delta_l = left_wheel.read_delta();
    let mut delta_r = right_wheel.read_delta();
    {
        let mut tbf = TxBuf {
            buf: [0; 128],
            len: 0,
        };
        write!(tbf, "[motor test 2] test result enc_l = {},  enc_r = {}\r\n", delta_l, delta_r).expect("String is over length...");
        tx.blocking_write(&tbf.buf[..tbf.len]).expect("USART2 write failed...");
    }
    loop {
        let mut tbf = TxBuf {
            buf: [0; 128],
            len: 0,
        };
        // ラインセンサ・マーカのデバッグに不要なためコメントアウト
        // let raw_sw_adc = adc2.blocking_read(
        //     &mut sw_pin,
        //     SampleTime::CYCLES12_5,
        // );
        // let swst:SwitchState = classify_switch(raw_sw_adc);
        // let raw_battery_adc = adc1.blocking_read(
        //     &mut battery_pin,
        //     SampleTime::CYCLES12_5,
        // );
        // let voltage = battery_voltage(raw_battery_adc);

        // エンコーダのデバッグに不要なためコメントアウト
        // let line: [u16; 4] = [
        //     adc2.blocking_read(&mut line_ll_pin,SampleTime::CYCLES12_5),
        //     adc2.blocking_read(&mut line_lc_pin,SampleTime::CYCLES12_5),
        //     adc2.blocking_read(&mut line_rc_pin,SampleTime::CYCLES12_5),
        //     adc2.blocking_read(&mut line_rr_pin,SampleTime::CYCLES12_5),
        // ];

        // let left = adc1.blocking_read(
        //     &mut left_pin,
        //     SampleTime::CYCLES12_5,
        // );
        // let right = adc2.blocking_read(
        //     &mut right_pin,
        //     SampleTime::CYCLES12_5,
        // );

        // エンコーダのデバッグに不要なためコメントアウト
        // let markers = MarkerRaw {
        //     left: adc1.blocking_read(&mut left_pin, SampleTime::CYCLES12_5),
        //     right: adc2.blocking_read(&mut right_pin, SampleTime::CYCLES12_5),
        // };

        // ラインセンサ・マーカのデバッグに不要なためコメントアウト
        // write!(tbf, "count = {}, {}, sw = {:?}, battery = {:.3}V({})\r\n", count, raw_sw_adc, swst, voltage, raw_battery_adc).expect("String is over length...");
        // エンコーダのデバッグに不要なためコメントアウト
        // write!(tbf, "count = {}, line = {:?}, marker = ({},{}) \r\n", count, line, markers.left, markers.right).expect("String is over length...");
        delta_l = left_wheel.read_delta();
        delta_r = right_wheel.read_delta();
        write!(tbf, "count = {},  enc = ({},{}),({},{})\r\n", count, left_wheel.count(), delta_l, right_wheel.count(),delta_r).expect("String is over length...");
        tx.blocking_write(&tbf.buf[..tbf.len]).expect("USART2 write failed...");
        count = count.wrapping_add(1);
        blink(&mut led).await;
    }
}

async fn blink(led: &mut Output<'_>) {
    led.set_high();
    Timer::after(Duration::from_millis(125)).await;
    led.set_low();
    Timer::after(Duration::from_millis(375)).await;
}

fn classify_switch(raw_sw_adc: u16) -> SwitchState {
    match raw_sw_adc {
        2658..=3006 => SwitchState::Both,
        3007..=3338 => SwitchState::Sw2,
        3339..=3776 => SwitchState::Sw1,
        3777..=4095 => SwitchState::Released,
        _  => SwitchState::Invalid,
    }
}

// ラインセンサ・マーカのデバッグに不要なためコメントアウト
// fn battery_voltage(raw_battery_adc: u16) -> f32 {
//     f32::from(raw_battery_adc) * BATTERY_ADC_GAIN + BATTERY_ADC_OFFSET
// }
