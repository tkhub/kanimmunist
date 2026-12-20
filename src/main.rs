#![no_std]
#![no_main]

mod control;

use core::fmt::{self, Write as _};
use embassy_executor::Spawner;
use embassy_stm32::adc::{Adc, AdcChannel, AdcConfig, Exten, SampleTime};
use embassy_stm32::gpio::{Level, Output, OutputType, Speed};
use embassy_stm32::time::Hertz;
use embassy_stm32::timer::Ch1;
use embassy_stm32::timer::low_level::{CountingMode, MasterMode, RoundTo, Timer as HardwareTimer};
use embassy_stm32::timer::qei::{Config as EncoderConfig, Qei};
use embassy_stm32::timer::simple_pwm::{PwmPin, SimplePwm};
use embassy_stm32::usart::{Config as UsartConfig, DataBits, Parity, StopBits, Uart};
use embassy_time::{Duration, Timer};
use panic_probe as _;

use control::{
    AppController, ButtonDetector, BuzzerCue, LineController, MarkerDetector, SensorProcessor,
    update_run_length,
};

embassy_stm32::bind_interrupts!(struct Irqs {
    DMA1_CHANNEL1 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::DMA1_CH1>;
    DMA1_CHANNEL2 => embassy_stm32::dma::InterruptHandler<embassy_stm32::peripherals::DMA1_CH2>;
});

const DEBUG_UART_BAUDRATE: u32 = 115_200;
const ADC_SAMPLE_TIME: SampleTime = SampleTime::CYCLES12_5;
const ADC1_CHANNEL_COUNT: usize = 2;
const ADC2_CHANNEL_COUNT: usize = 6;
const ADC_DMA_BUFFER_SCAN_COUNT: usize = 8;
const MOTOR_PWM_FREQUENCY_HZ: u32 = 20_000;
const BUZZER_FREQUENCY_HZ: u32 = 440;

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
    config.rcc.mux.adc12sel = embassy_stm32::rcc::mux::Adcsel::SYS;

    let p = embassy_stm32::init(config);
    let _led = Output::new(p.PB8, Level::Low, Speed::Low);
    let mut direction_left = Output::new(p.PA10, Level::High, Speed::Low);
    let mut direction_right = Output::new(p.PB6, Level::Low, Speed::Low);

    let mut uart_config = UsartConfig::default();
    uart_config.baudrate = DEBUG_UART_BAUDRATE;
    uart_config.data_bits = DataBits::DataBits8;
    uart_config.parity = Parity::ParityNone;
    uart_config.stop_bits = StopBits::STOP1;
    let mut debug_uart = Uart::new_blocking(p.USART2, p.PA3, p.PA2, uart_config)
        .expect("USART2 initialization failed");

    let buzzer_pin = PwmPin::<embassy_stm32::peripherals::TIM3, embassy_stm32::timer::Ch2>::new(
        p.PA4,
        OutputType::PushPull,
    );
    let mut buzzer_timer = SimplePwm::new(
        p.TIM3,
        None,
        Some(buzzer_pin),
        None,
        None,
        Hertz::hz(BUZZER_FREQUENCY_HZ),
        CountingMode::EdgeAlignedUp,
    );
    let mut buzzer_pwm = buzzer_timer.ch2();
    buzzer_pwm.set_duty_cycle_fully_off();
    buzzer_pwm.enable();

    let left_pwm_pin =
        PwmPin::<embassy_stm32::peripherals::TIM16, Ch1>::new(p.PB4, OutputType::PushPull);
    let mut left_pwm_timer = SimplePwm::new(
        p.TIM16,
        Some(left_pwm_pin),
        None,
        None,
        None,
        Hertz::hz(MOTOR_PWM_FREQUENCY_HZ),
        CountingMode::EdgeAlignedUp,
    );
    let mut left_pwm = left_pwm_timer.ch1();
    left_pwm.set_duty_cycle_fully_off();
    left_pwm.enable();

    let right_pwm_pin =
        PwmPin::<embassy_stm32::peripherals::TIM17, Ch1>::new(p.PB5, OutputType::PushPull);
    let mut right_pwm_timer = SimplePwm::new(
        p.TIM17,
        Some(right_pwm_pin),
        None,
        None,
        None,
        Hertz::hz(MOTOR_PWM_FREQUENCY_HZ),
        CountingMode::EdgeAlignedUp,
    );
    let mut right_pwm = right_pwm_timer.ch1();
    right_pwm.set_duty_cycle_fully_off();
    right_pwm.enable();

    let encoder_left = Qei::new(p.TIM1, p.PA8, p.PA9, EncoderConfig::default());
    let encoder_right = Qei::new(p.TIM4, p.PA11, p.PA12, EncoderConfig::default());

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

    let adc_trigger_timer = HardwareTimer::new(p.TIM6);
    adc_trigger_timer.set_frequency(Hertz::khz(1), RoundTo::Slower);
    adc_trigger_timer
        .regs_basic()
        .cr2()
        .modify(|register| register.set_mms(MasterMode::UPDATE));
    adc1.start();
    adc2.start();
    adc_trigger_timer.start();

    {
        let mut writer = UartWriter(&mut debug_uart);
        writeln!(
            &mut writer,
            "Rust line-run controller ready: UART {} baud, ADC 1 kHz",
            DEBUG_UART_BAUDRATE
        )
        .expect("UART status output failed");
    }

    let mut sensors = SensorProcessor::new();
    let mut marker_detector = MarkerDetector::new();
    let mut button_detector = ButtonDetector::new();
    let mut app = AppController::new();
    let mut line_controller = LineController::new();
    let mut pending_marker = None;
    let mut adc1_latest = [0u16; ADC1_CHANNEL_COUNT];
    let mut adc2_latest = [0u16; ADC2_CHANNEL_COUNT];
    let mut control_divider = 0u8;
    let mut telemetry_divider = 0u16;
    let mut buzzer_remaining_ms = 0u16;
    let mut encoder_left_last = encoder_left.count();
    let mut encoder_right_last = encoder_right.count();
    let mut encoder_left_total = 0i32;
    let mut encoder_right_total = 0i32;
    let mut run_length_mm = 0.0;

    loop {
        Timer::after(Duration::from_millis(1)).await;

        let adc1_count = adc1.read_latest(&mut adc1_latest);
        let adc2_count = adc2.read_latest(&mut adc2_latest);
        if adc1_count != ADC1_CHANNEL_COUNT || adc2_count != ADC2_CHANNEL_COUNT {
            set_motor_output(
                0.0,
                0.0,
                &mut direction_left,
                &mut direction_right,
                &mut left_pwm,
                &mut right_pwm,
            );
            continue;
        }

        let (line_position, line_binary, marker_flags) = sensors.update(&adc1_latest, &adc2_latest);
        if let Some(event) = marker_detector.sample_1ms(marker_flags, line_binary, 10) {
            pending_marker = Some(event);
        }

        let mut cue = BuzzerCue::None;
        control_divider += 1;
        if control_divider == 10 {
            control_divider = 0;
            let left_count = encoder_left.count();
            let right_count = encoder_right.count();
            encoder_left_total -= i32::from(left_count.wrapping_sub(encoder_left_last) as i16);
            encoder_right_total -= i32::from(right_count.wrapping_sub(encoder_right_last) as i16);
            encoder_left_last = left_count;
            encoder_right_last = right_count;
            run_length_mm = update_run_length(encoder_left_total, encoder_right_total);

            let button_event = button_detector.sample_10ms(adc2_latest[5]);
            cue = app.step_10ms(
                button_event,
                pending_marker.take(),
                line_binary,
                run_length_mm,
            );
        }

        let (power, brake_gain) = app.drive_command();
        let (left_power, right_power) = line_controller.output(line_position, power, brake_gain);
        set_motor_output(
            left_power,
            right_power,
            &mut direction_left,
            &mut direction_right,
            &mut left_pwm,
            &mut right_pwm,
        );

        if cue != BuzzerCue::None {
            buzzer_remaining_ms = match cue {
                BuzzerCue::None => 0,
                BuzzerCue::Short => 100,
                BuzzerCue::Medium => 250,
                BuzzerCue::Long => 500,
            };
            buzzer_pwm.set_duty_cycle_percent(50);
        } else if buzzer_remaining_ms > 0 {
            buzzer_remaining_ms -= 1;
            if buzzer_remaining_ms == 0 {
                buzzer_pwm.set_duty_cycle_fully_off();
            }
        }

        telemetry_divider += 1;
        if telemetry_divider == 1000 {
            telemetry_divider = 0;
            let battery_raw = adc1_latest[1];
            let battery_mv = u32::from(battery_raw) * 2426 / 1000 + 167;
            let mut writer = UartWriter(&mut debug_uart);
            writeln!(
                &mut writer,
                "state={}, line={}, marker={}, battery={}.{:03} V (raw={}), switch_adc={}, run_mm={}",
                app.state_id(),
                line_binary,
                marker_flags,
                battery_mv / 1000,
                battery_mv % 1000,
                battery_raw,
                adc2_latest[5],
                run_length_mm as i32
            )
            .expect("UART telemetry output failed");
        }
    }
}

fn set_motor_output(
    left_power: f32,
    right_power: f32,
    direction_left: &mut Output<'_>,
    direction_right: &mut Output<'_>,
    left_pwm: &mut embassy_stm32::timer::simple_pwm::SimplePwmChannel<
        '_,
        embassy_stm32::peripherals::TIM16,
    >,
    right_pwm: &mut embassy_stm32::timer::simple_pwm::SimplePwmChannel<
        '_,
        embassy_stm32::peripherals::TIM17,
    >,
) {
    let left_power = clamp_motor_power(left_power);
    let right_power = clamp_motor_power(right_power);

    if left_power < 0.0 {
        direction_left.set_low();
    } else {
        direction_left.set_high();
    }
    if right_power < 0.0 {
        direction_right.set_high();
    } else {
        direction_right.set_low();
    }

    let left_duty = (left_pwm.max_duty_cycle() as f32 * left_power.abs()) as u32;
    let right_duty = (right_pwm.max_duty_cycle() as f32 * right_power.abs()) as u32;
    left_pwm.set_duty_cycle(left_duty);
    right_pwm.set_duty_cycle(right_duty);
}

fn clamp_motor_power(power: f32) -> f32 {
    if !power.is_finite() || power.abs() < 0.05 {
        0.0
    } else {
        power.clamp(-1.0, 1.0)
    }
}
