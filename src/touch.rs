use defmt::info;
use embassy_time::Timer;
use embedded_hal::spi::SpiDevice;
use esp_hal::gpio::Input;

pub struct Point {
    x: u16,
    y: u16,
}

pub struct XPT2046<SPI> {
    spi: SPI,
}

impl<SPI, E> XPT2046<SPI>
where
    SPI: SpiDevice<u8, Error = E>,
{
    pub fn new(spi: SPI) -> Self {
        Self { spi }
    }

    pub fn read(&mut self) -> Result<Point, E> {
        const CMD_X: u8 = 0x90;
        const CMD_Y: u8 = 0xD0;

        Ok(Point {
            x: self.read_value(CMD_X)?,
            y: self.read_value(CMD_Y)?,
        })
    }

    fn read_value(&mut self, cmd: u8) -> Result<u16, E> {
        let mut buf = [cmd, 0, 0];
        self.spi.transfer_in_place(&mut buf)?;
        info!("Bytes: {:b} {:b}", buf[1], buf[2]);
        let value = ((buf[1] as u16) << 8 | buf[2] as u16) >> 3;
        Ok(value)
    }
}

#[embassy_executor::task]
pub async fn task(mut irq: Input<'static>, mut device: XPT2046<crate::SpiDevice>) -> ! {
    loop {
        irq.wait_for_falling_edge().await;

        loop {
            defmt::info!("Touch panel Loop");
            Timer::after_millis(10).await;

            if let Ok(point) = device.read() {
                defmt::info!("Touch {}, {}", point.x, point.y);
            }

            if irq.is_high() {
                break;
            }
        }
    }
}
