use crate::mmio;

pub const USART1: usize = 0x4001_3800;

const SR: usize = 0x00;
const DR: usize = 0x04;
const BRR: usize = 0x08;
const CR1: usize = 0x0C;

const TXE: u32 = 1 << 7;
const TC: u32 = 1 << 6;

const UE: u32 = 1 << 13;
const TE: u32 = 1 << 3;

pub fn init_tx(base: usize, clock_hz: u32, baud: u32) {
    mmio::write(base + BRR, (clock_hz + baud / 2) / baud);

    mmio::write(base + CR1, UE | TE);
}

pub fn putc(base: usize, byte: u8) {
    while mmio::read(base + SR) & TXE == 0 {}

    mmio::write(base + DR, byte as u32);
}

pub fn puts(base: usize, message: &str) {
    for byte in message.bytes() {
        putc(base, byte);
    }
}

pub fn flush(base: usize) {
    while mmio::read(base + SR) & TC == 0 {}
}
