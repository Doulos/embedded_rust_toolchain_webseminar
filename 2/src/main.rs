#![no_main]
#![no_std]

use panic_halt as _;

use core::fmt::Write;
use cortex_m_rt::entry;
//use nb::block;
use stm32f1xx_hal::{
    pac,
    prelude::*,
    serial::{Config, Serial},
};

#[entry]
fn main() -> ! {
    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();

    // Take ownership over the raw flash and rcc devices and convert them into the
    // corresponding HAL structs
    let mut flash = dp.FLASH.constrain();
    let rcc = dp.RCC.constrain();
    let mut afio = dp.AFIO.constrain();

    // Freeze the configuration of all the clocks in the system and store the frozen
    // frequencies in `clocks`
    let clocks = rcc.cfgr.sysclk(8.MHz()).freeze(&mut flash.acr);

    // Prepare the GPIOA peripheral
    let mut gpioa = dp.GPIOA.split();

    // Configure PA9 as a push-pull output, for use as the USART1 TX pin
    let tx_pin = gpioa.pa9.into_alternate_push_pull(&mut gpioa.crh);
    // Configure PA10 as a floating input, for use as the USART1 RX pin
    let rx_pin = gpioa.pa10;

    // Set up the USART1 peripheral
    let mut serial = Serial::new(
        dp.USART1,
        (tx_pin, rx_pin),
        &mut afio.mapr,
        Config::default()
            .baudrate(115200.bps())
            .wordlength_8bits()
            .parity_none(),
        &clocks,
    );

    // --- Main application loop ---
    loop {
        writeln!(serial, "UART Demo: Aye Aye Captain! \r\n").unwrap();
    }
}
