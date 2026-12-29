use core::sync::atomic::{AtomicBool, Ordering};

use super::gpio::{PA9, PC13};
use super::rcc::Rcc;
use super::usart::Usart1;

static TAKEN: AtomicBool = AtomicBool::new(false);

pub struct Peripherals {
    pub rcc: Rcc,
    pub pa9: PA9,
    pub pc13: PC13,
    pub usart1: Usart1,
}

impl Peripherals {
    pub fn take() -> Option<Self> {
        let result = TAKEN.compare_exchange(false, true, Ordering::Relaxed, Ordering::Relaxed);

        if result.is_err() {
            return None;
        }

        return Some(Self {
            rcc: Rcc::new(),
            pa9: PA9::new(),
            pc13: PC13::new(),
            usart1: Usart1::new(),
        });
    }
}
