#![no_std]

use display_interface_spi::SPIInterface;
use embassy_embedded_hal::shared_bus::blocking::spi::SpiDevice;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use esp_hal::{Blocking, gpio::Output, spi::master::Spi};
use ili9341::Ili9341;

#[macro_use]
extern crate alloc;

pub mod ui;

pub type Display = Ili9341<
    SPIInterface<
        SpiDevice<'static, CriticalSectionRawMutex, Spi<'static, Blocking>, Output<'static>>,
        Output<'static>,
    >,
    Output<'static>,
>;
