#![no_std]
#![no_main]

use core::fmt::Write;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::usart::{Config as UartConfig, UartTx};
use embassy_time::{Duration, Timer};
use panic_probe as _;

struct TxBuf {
    buf: [u8; 16],
    len: usize,
}
impl core::fmt::Write for TxBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        // ① 書き込み後の長さを計算
        let attatched_size = self.len + s.len();
        
        // ② バッファ容量を超える場合はエラーを返す
        if self.buf.len() < attatched_size {
            return Err(core::fmt::Error);
        }

        // ③ バッファの末尾に文字列をコピー
        self.buf[self.len..attatched_size].copy_from_slice(s.as_bytes());

        // ④ 使用済みバイト数を更新
        self.len = attatched_size;

        // ⑤ 成功を返す
        Ok(())
    }
}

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
    // let mut count : u16 = 0;
    let mut count : u16 = 65530;
    loop {
        let mut tbf = TxBuf {
            buf: [0; 16],
            len: 0,
        };
        write!(tbf, "count = {}\r\n", count).expect("String is over length...");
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
