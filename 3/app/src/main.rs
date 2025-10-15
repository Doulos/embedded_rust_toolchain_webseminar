#![deny(unsafe_code)]
#![no_std]
#![no_main]

use nb::block;
use panic_halt as _;
use rtt_target::{rprintln, rtt_init_print};

use cortex_m_rt::entry;
use stm32f1xx_hal::{pac, prelude::*, timer::Timer};

#[entry]
fn main() -> ! {
    // Initialise RTT
    rtt_init_print!();
    rprintln!("Blinky application starting");

    // Get access to the core peripherals from the cortex-m crate
    let (cp, dp) = (
        cortex_m::Peripherals::take().unwrap(),
        pac::Peripherals::take().unwrap(),
    );

    let mut rcc = dp.RCC.constrain();

    // Acquire the GPIOB peripheral
    let mut gpiob = dp.GPIOB.split(&mut rcc);

    // Configure gpio C pin 13 as a push-pull output
    let mut led = gpiob.pb9.into_push_pull_output(&mut gpiob.crh);

    // Configure the syst timer to trigger an update every second
    let mut timer = Timer::syst(cp.SYST, &rcc.clocks).counter_hz();
    timer.start(1.Hz()).unwrap();

    // Set initial LED state
    led.set_high();

    // Wait for the timer to trigger an update and change the state of the LED
    loop {
        block!(timer.wait()).unwrap();
        led.toggle();
    }
}
