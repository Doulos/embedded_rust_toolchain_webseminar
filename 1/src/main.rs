#![deny(unsafe_code)]
#![no_main]
#![no_std]

// Halt on panic
use panic_halt as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::{pac, prelude::*};

use cortex_m_semihosting::hprintln;

#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {
    loop {
        hprintln!("Aye Aye Captain!");
    }
}
