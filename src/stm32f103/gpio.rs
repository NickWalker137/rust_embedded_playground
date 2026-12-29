use crate::mmio;

pub const GPIOA: usize = 0x4001_0800;
pub const GPIOB: usize = 0x4001_0C00;
pub const GPIOC: usize = 0x4001_1000;

const CRL: usize = 0x00;
const CRH: usize = 0x04;
const BSRR: usize = 0x10;

#[repr(u32)]
pub enum OutputSpeed {
    MHz10 = 0b01,
    MHz2 = 0b10,
    MHz50 = 0b11,
}

#[repr(u32)]
pub enum OutputConfig {
    PushPull = 0b00,
    OpenDrain = 0b01,
    AlternatePushPull = 0b10,
    AlternateOpenDrain = 0b11,
}

const fn config_shift(pin: u32) -> u32 {
    (pin % 8) * 4
}

fn configure(base: usize, pin: u32, config: u32) {
    assert!(pin < 16);
    assert!(config < 16);

    let register = base + if pin < 8 { CRL } else { CRH };
    let shift = config_shift(pin);

    mmio::modify(register, 0b1111 << shift, config << shift);
}

pub fn configure_output(base: usize, pin: u32, speed: OutputSpeed, config: OutputConfig) {
    let bits = ((config as u32) << 2) | (speed as u32);

    configure(base, pin, bits);
}

pub fn set_high(base: usize, pin: u32) {
    assert!(pin < 16);

    mmio::write(base + BSRR, 1 << pin);
}

pub fn set_low(base: usize, pin: u32) {
    assert!(pin < 16);

    mmio::write(base + BSRR, 1 << (pin + 16));
}
