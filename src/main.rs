#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use panic_probe as _;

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

    let p = embassy_stm32::init(config);
    // D13/PB8を出力に設定する。初期値はLow。
    let _led = Output::new(p.PB8, Level::Low, Speed::Low);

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

    // 割り込みでLEDを制御するため、メインループでは省電力待機する。
    loop {
        cortex_m::asm::wfi();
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
