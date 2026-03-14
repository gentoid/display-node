#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use core::cell::RefCell;

use defmt::info;
use display_interface_spi::SPIInterface;
use display_node::{CriticalMutex, touch, ui};
use embassy_embedded_hal::shared_bus::blocking;
use embassy_executor::Spawner;
use embassy_sync::blocking_mutex::Mutex;
use embassy_time::{Duration, Timer};
use esp_hal::Async;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::spi::master::Config;
use esp_hal::time::Rate;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::{clock::CpuClock, spi::master::Spi};
use ili9341::{DisplaySize240x320, Ili9341, Orientation};
use static_cell::StaticCell;
use {esp_backtrace as _, esp_println as _};

extern crate alloc;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 1.2.0

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 65536);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let sw_interrupt =
        esp_hal::interrupt::software::SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
    esp_rtos::start(timg0.timer0, sw_interrupt.software_interrupt0);

    info!("Embassy initialized!");

    let radio_init = esp_radio::init().expect("Failed to initialize Wi-Fi/BLE controller");
    let (mut _wifi_controller, _interfaces) =
        esp_radio::wifi::new(&radio_init, peripherals.WIFI, Default::default())
            .expect("Failed to initialize Wi-Fi controller");

    // TODO: Spawn some tasks
    let _ = spawner;

    let miso = peripherals.GPIO0;
    let sclk = peripherals.GPIO1;
    let mosi = peripherals.GPIO2;

    let dc = Output::new(peripherals.GPIO3, Level::Low, OutputConfig::default());
    let rst = Output::new(peripherals.GPIO5, Level::High, OutputConfig::default());
    let display_cs = Output::new(peripherals.GPIO4, Level::High, OutputConfig::default());

    let touch_cs = Output::new(peripherals.GPIO6, Level::High, OutputConfig::default());
    let touch_irq = Input::new(
        peripherals.GPIO7,
        InputConfig::default().with_pull(esp_hal::gpio::Pull::Up),
    );

    let spi = Spi::new(
        peripherals.SPI2,
        Config::default().with_frequency(Rate::from_mhz(1)),
    )
    .unwrap()
    .with_miso(miso)
    .with_mosi(mosi)
    .with_sck(sclk)
    .into_async();

    let spi: &'static mut _ = {
        let spi: CriticalMutex<Spi<_>> = Mutex::new(RefCell::new(spi));
        static SPI_MUTEX: StaticCell<CriticalMutex<Spi<'_, Async>>> = StaticCell::new();
        SPI_MUTEX.init(spi)
    };

    let display_spi_dev = blocking::spi::SpiDevice::new(spi, display_cs);

    let di = SPIInterface::new(display_spi_dev, dc);

    let display = Ili9341::new(
        di,
        rst,
        &mut Delay::new(),
        Orientation::Landscape,
        DisplaySize240x320,
    )
    .unwrap();

    let touch_spi_dev = blocking::spi::SpiDevice::new(spi, touch_cs);

    let touch_panel = touch::XPT2046::new(
        touch_spi_dev,
        display.width() as u16,
        display.height() as u16,
    );

    info!("Hello world!");
    Timer::after(Duration::from_secs(1)).await;

    spawner.must_spawn(ui::task(display));
    spawner.must_spawn(touch::task(touch_irq, touch_panel));

    loop {
        // display.clear_screen(34556).unwrap();
        // Timer::after(Duration::from_millis(500)).await;
        // display.clear_screen(9856).unwrap();
        Timer::after(Duration::from_secs(60)).await;
        // info!("Loop");
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.0.0/examples
}
