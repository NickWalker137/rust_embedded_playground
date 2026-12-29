use super::gpio::{GPIOA, GPIOB, GPIOC};
use crate::mmio;

const BASE: usize = 0x4002_1000;
const APB2ENR: usize = BASE + 0x18;

const IOPAEN: u32 = 1 << 2;
const IOPBEN: u32 = 1 << 3;
const IOPCEN: u32 = 1 << 4;
const USART1EN: u32 = 1 << 14;

const HSI_HZ: u32 = 8_000_000;

pub struct Rcc {
    _private: (),
}

impl Rcc {
    pub(super) fn new() -> Self {
        return Self { _private: () };
    }

    fn enable_apb2(&mut self, mask: u32) {
        mmio::set_bits(APB2ENR, mask);
    }

    pub fn enable_gpio<const PORT: usize>(&mut self) {
        let mask = match PORT {
            GPIOA => IOPAEN,
            GPIOB => IOPBEN,
            GPIOC => IOPCEN,
            _ => panic!("Unsupported GPIO port"),
        };

        self.enable_apb2(mask);
    }

    pub fn enable_usart1(&mut self) {
        self.enable_apb2(USART1EN);
    }

    pub fn pclk2_hz(&self) -> u32 {
        return HSI_HZ;
    }
}
