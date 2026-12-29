use super::rcc::Rcc;
use crate::mmio;
use core::marker::PhantomData;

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

fn configure_output(base: usize, pin: u32, speed: OutputSpeed, config: OutputConfig) {
    let bits = ((config as u32) << 2) | (speed as u32);

    configure(base, pin, bits);
}

fn set_high(base: usize, pin: u32) {
    assert!(pin < 16);

    mmio::write(base + BSRR, 1 << pin);
}

fn set_low(base: usize, pin: u32) {
    assert!(pin < 16);

    mmio::write(base + BSRR, 1 << (pin + 16));
}

pub struct Unconfigured;
pub struct Output;
pub struct AlternateOutput;

pub enum Level {
    Low,
    High,
}

pub struct Pin<const PORT: usize, const N: u32, Mode> {
    _mode: PhantomData<Mode>,
}

impl<const PORT: usize, const N: u32> Pin<PORT, N, Output> {
    pub fn set_high(&mut self) {
        set_high(PORT, N);
    }

    pub fn set_low(&mut self) {
        set_low(PORT, N);
    }
}

impl<const PORT: usize, const N: u32> Pin<PORT, N, Unconfigured> {
    pub(super) fn new() -> Self {
        return Self { _mode: PhantomData };
    }

    pub fn into_output(
        self,
        rcc: &mut Rcc,
        speed: OutputSpeed,
        level: Level,
    ) -> Pin<PORT, N, Output> {
        rcc.enable_gpio::<PORT>();

        match level {
            Level::Low => set_low(PORT, N),
            Level::High => set_high(PORT, N),
        }

        configure_output(PORT, N, speed, OutputConfig::PushPull);

        return Pin { _mode: PhantomData };
    }

    pub fn into_alternate_output(
        self,
        rcc: &mut Rcc,
        speed: OutputSpeed,
    ) -> Pin<PORT, N, AlternateOutput> {
        rcc.enable_gpio::<PORT>();

        configure_output(PORT, N, speed, OutputConfig::AlternatePushPull);

        return Pin { _mode: PhantomData };
    }
}

pub type PA9 = Pin<GPIOA, 9, Unconfigured>;
pub type PC13 = Pin<GPIOC, 13, Unconfigured>;
