use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::Timer;
use embedded_graphics::prelude::Point;
use embedded_hal::spi::SpiDevice;
use esp_hal::gpio::Input;

pub(crate) static TOUCH_POINTS: Channel<CriticalSectionRawMutex, DisplayPoint, 8> = Channel::new();

static TOUCH_MIN: u16 = 200;
static TOUCH_MAX: u16 = 3800;

struct TouchPoint {
    x: u16,
    y: u16,
}

pub struct DisplayPoint {
    pub x: u16,
    pub y: u16,
}

impl TouchPoint {
    fn to_display_point(&self, width: u16, height: u16) -> DisplayPoint {
        DisplayPoint {
            x: map(self.x, TOUCH_MIN, TOUCH_MAX, width),
            y: map(self.y, TOUCH_MIN, TOUCH_MAX, height),
        }
    }
}

impl From<DisplayPoint> for Point {
    fn from(point: DisplayPoint) -> Self {
        Self {
            x: point.x as i32,
            y: point.y as i32,
        }
    }
}

pub struct XPT2046<SPI> {
    spi: SPI,
    width: u16,
    height: u16,
}

impl<SPI, E> XPT2046<SPI>
where
    SPI: SpiDevice<u8, Error = E>,
{
    pub fn new(spi: SPI, width: u16, height: u16) -> Self {
        Self { spi, width, height }
    }

    pub fn read(&mut self) -> Result<Option<DisplayPoint>, E> {
        const AVG_AMOUNT: usize = 5;
        let mut xs = [0u16; AVG_AMOUNT];
        let mut ys = [0u16; AVG_AMOUNT];

        for i in 0..AVG_AMOUNT {
            xs[i] = self.read_value(0x90)?;
            ys[i] = self.read_value(0xD0)?;
        }

        let point = TouchPoint {
            x: median5(&mut xs),
            y: median5(&mut ys),
        };

        if !valid(point.x) || !valid(point.y) {
            return Ok(None);
        }

        Ok(Some(point.to_display_point(self.width, self.height)))
    }

    fn read_value(&mut self, cmd: u8) -> Result<u16, E> {
        let mut buf = [cmd, 0, 0];
        self.spi.transfer_in_place(&mut buf)?;

        let value = ((buf[1] as u16) << 8 | buf[2] as u16) >> 3;

        Ok(value)
    }
}

fn valid(value: u16) -> bool {
    value > 50 && value < 4000
}

fn median5(slice: &mut [u16; 5]) -> u16 {
    slice.sort_unstable();
    slice[2]
}

fn map(value: u16, min: u16, max: u16, out_max: u16) -> u16 {
    let value = value.clamp(min, max) - min;
    out_max - ((value as u32 * out_max as u32) / (max - min) as u32) as u16
}

#[embassy_executor::task]
pub async fn task(mut irq: Input<'static>, mut device: XPT2046<crate::SpiDevice>) -> ! {
    loop {
        irq.wait_for_falling_edge().await;

        loop {
            Timer::after_millis(5).await;

            if let Ok(Some(point)) = device.read() {
                TOUCH_POINTS.send(point).await;
            }

            if irq.is_high() {
                break;
            }
        }
    }
}
