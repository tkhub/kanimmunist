#![no_std]
#![no_main]

use core::fmt::Write;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, OutputType, Speed};
use embassy_stm32::usart::{Config as UartConfig, Uart};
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
async fn main(spawner: Spawner) {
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
    let led = Output::new(p.PB8, Level::Low, Speed::Low);
    spawner.spawn(led_task(led)).unwrap();
    let mut uart= Uart::new_blocking(
        p.USART2,
        p.PA3,
        p.PA2,
        // defaultは115200bps, 8N1のため明示しない
        UartConfig::default(),
    ).expect("USART initialization failed...");
    uart.blocking_write(b"Hello, Rust!\r\n").expect("USART2 write failed...");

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
    let mut onebuf = [0u8; 1];
    loop {
        uart.blocking_read(&mut onebuf).unwrap();
        uart.blocking_write(&onebuf).unwrap();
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

#[embassy_executor::task]
async fn led_task(mut led: Output<'static>) {
    loop {
        blink(&mut led).await;
    }
}

