use crate::mmio;

const BASE: usize = 0x4002_1000;
const APB2ENR: usize = BASE + 0x18;

pub const IOPAEN: u32  = 1 << 2;
pub const IOPBEN: u32  = 1 << 3;
pub const IOPCEN: u32  = 1 << 4;
pub const USART1EN: u32 = 1 << 14;

pub const HSI_HZ: u32 = 8_000_000;

pub fn enable_apb2(mask: u32) {
    mmio::set_bits(APB2ENR, mask);

    // Peripheral clock enable readback
    let _ = mmio::read(APB2ENR);
}