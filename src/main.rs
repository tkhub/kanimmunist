#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Duration, Timer};
use panic_probe as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    let mut led = Output::new(p.PB8, Level::Low, Speed::Low);
    loop {
        led.set_high();
        Timer::after(Duration::from_millis(125)).await;
        // Timer::after(Duration::from_millis(750)).await;
        // Timer::after(Duration::from_millis(1000)).await;
        led.set_low();
        Timer::after(Duration::from_millis(375)).await;
        // Timer::after(Duration::from_millis(250)).await;
        // Timer::after(Duration::from_millis(500)).await;
    }
}
