use crate::stm32f103::gpio::{Level, Output, OutputSpeed, Pin, Unconfigured};

use crate::stm32f103::rcc::Rcc;

pub struct Led<const PORT: usize, const N: u32> {
    pin: Pin<PORT, N, Output>,
}

impl<const PORT: usize, const N: u32> Led<PORT, N> {
    pub fn active_low(pin: Pin<PORT, N, Unconfigured>, rcc: &mut Rcc) -> Self {
        let pin = pin.into_output(rcc, OutputSpeed::MHz2, Level::High);

        return Self { pin };
    }

    pub fn on(&mut self) {
        self.pin.set_low();
    }

    pub fn off(&mut self) {
        self.pin.set_high();
    }
}
