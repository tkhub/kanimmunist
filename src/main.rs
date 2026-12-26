#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::usart::{Config as UartConfig, UartTx};
use embassy_time::{Duration, Timer};
use panic_probe as _;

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
    loop {
        blink(&mut led).await;
    }
}

async fn blink(led: &mut Output<'_>) {
    led.set_high();
    Timer::after(Duration::from_millis(125)).await;
    led.set_low();
    Timer::after(Duration::from_millis(375)).await;
}
