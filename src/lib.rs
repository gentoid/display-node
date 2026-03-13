#![no_std]

use core::cell::RefCell;

use display_interface_spi::SPIInterface;
use embassy_embedded_hal::shared_bus::blocking::spi;
use embassy_sync::blocking_mutex::{
    Mutex,
    raw::{CriticalSectionRawMutex, NoopRawMutex},
};
use esp_hal::{Async, gpio::Output, spi::master::Spi};
use ili9341::Ili9341;

#[macro_use]
extern crate alloc;

pub type CriticalMutex<T> = Mutex<CriticalSectionRawMutex, RefCell<T>>;
pub type NoopMutex<T> = Mutex<NoopRawMutex, RefCell<T>>;

pub mod touch;
pub mod ui;

pub type SpiDevice =
    spi::SpiDevice<'static, CriticalSectionRawMutex, Spi<'static, Async>, Output<'static>>;

pub type SpiInterface = SPIInterface<SpiDevice, Output<'static>>;

pub type Display = Ili9341<SpiInterface, Output<'static>>;
