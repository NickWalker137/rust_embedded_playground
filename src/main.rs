#![no_std]
#![no_main]

mod drivers;
mod mmio;
mod stm32f103;

use core::panic::PanicInfo;
use cortex_m_rt::entry;

use drivers::led::Led;
use stm32f103::Peripherals;

const BAUD_RATE: u32 = 115_200;

#[entry]
fn main() -> ! {
    let peripherals = Peripherals::take().unwrap();
    let mut rcc = peripherals.rcc;

    let mut led = Led::active_low(peripherals.pc13, &mut rcc);

    let mut uart = peripherals
        .usart1
        .into_tx(peripherals.pa9, &mut rcc, BAUD_RATE);

    led.on();

    uart.puts("bare metal Rust Hello World\r\n");
    uart.flush();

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
