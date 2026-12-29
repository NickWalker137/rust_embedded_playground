#![no_std]
#![no_main]

mod mmio;
mod stm32f103;

use core::panic::PanicInfo;
use cortex_m_rt::entry;

use gpio::{OutputConfig, OutputSpeed};
use stm32f103::{gpio, rcc, usart};

const LED_PIN: u32 = 13;
const UART_TX_PIN: u32 = 9;
const BAUD_RATE: u32 = 115_200;

#[entry]
fn main() -> ! {
    rcc::enable_apb2(rcc::IOPAEN | rcc::IOPCEN | rcc::USART1EN);

    // LED configuration

    gpio::set_high(gpio::GPIOC, LED_PIN);

    gpio::configure_output(
        gpio::GPIOC,
        LED_PIN,
        OutputSpeed::MHz2,
        OutputConfig::PushPull,
    );

    // UART TX configuration

    gpio::configure_output(
        gpio::GPIOA,
        UART_TX_PIN,
        OutputSpeed::MHz2,
        OutputConfig::AlternatePushPull,
    );

    usart::init_tx(usart::USART1, rcc::HSI_HZ, BAUD_RATE);

    // Application

    usart::puts(usart::USART1, "hello world!\r\n");

    usart::puts(usart::USART1, "bare metal Rust engaged!\r\n");

    gpio::set_low(gpio::GPIOC, LED_PIN);
    usart::puts(usart::USART1, "PC13 LED is ON\r\n");

    usart::flush(usart::USART1);

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
