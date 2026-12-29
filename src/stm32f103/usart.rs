use super::gpio::{AlternateOutput, GPIOA, OutputSpeed, PA9, Pin};
use crate::mmio;

use super::rcc::Rcc;

pub const USART1: usize = 0x4001_3800;

const SR: usize = 0x00;
const DR: usize = 0x04;
const BRR: usize = 0x08;
const CR1: usize = 0x0C;

const TXE: u32 = 1 << 7;
const TC: u32 = 1 << 6;

const UE: u32 = 1 << 13;
const TE: u32 = 1 << 3;

fn init_tx(base: usize, clock_hz: u32, baud: u32) {
    mmio::write(base + BRR, (clock_hz + baud / 2) / baud);

    mmio::write(base + CR1, UE | TE);
}

fn putc(base: usize, byte: u8) {
    while mmio::read(base + SR) & TXE == 0 {}

    mmio::write(base + DR, byte as u32);
}

fn puts(base: usize, message: &str) {
    for byte in message.bytes() {
        putc(base, byte);
    }
}

fn flush(base: usize) {
    while mmio::read(base + SR) & TC == 0 {}
}

pub struct Usart1 {
    _private: (),
}

pub struct Usart1Tx {
    _tx: Pin<GPIOA, 9, AlternateOutput>,
}

impl Usart1 {
    pub(super) fn new() -> Self {
        return Self { _private: () };
    }

    pub fn into_tx(self, tx: PA9, rcc: &mut Rcc, baud: u32) -> Usart1Tx {
        rcc.enable_usart1();

        let tx = tx.into_alternate_output(rcc, OutputSpeed::MHz2);

        init_tx(USART1, rcc.pclk2_hz(), baud);

        return Usart1Tx { _tx: tx };
    }
}

impl Usart1Tx {
    pub fn putc(&mut self, byte: u8) {
        putc(USART1, byte);
    }

    pub fn puts(&mut self, message: &str) {
        puts(USART1, message);
    }

    pub fn flush(&mut self) {
        flush(USART1);
    }
}
