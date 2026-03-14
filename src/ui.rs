use embassy_executor::task;
use embedded_graphics::{
    Drawable,
    pixelcolor::Rgb565,
    prelude::{DrawTarget, Point, Primitive, WebColors},
    primitives::{Circle, Line, PrimitiveStyle},
};
use u8g2_fonts::{
    FontRenderer,
    types::{FontColor, HorizontalAlignment, VerticalPosition},
};

use crate::{
    Display,
    touch::{DisplayPoint, TOUCH_POINTS},
};

const TEMP: f32 = 21.543;
const HUM: f32 = 48.732;
const PRESS: f32 = 1014.321;

#[task]
pub async fn task(mut display: Display) -> ! {
    display.clear_screen(0).unwrap();

    let x_mid = (display.width() / 2) as i32;
    draw_text(&mut display, &format!("{:.1} °C", TEMP), x_mid, 40).unwrap();
    draw_text(&mut display, &format!("{:.1} %", HUM), x_mid, 120).unwrap();
    draw_text(&mut display, &format!("{:.0} hPa", PRESS), x_mid, 200).unwrap();

    loop {
        let point = TOUCH_POINTS.receive().await;
        draw_point(&mut display, point);
        // Timer::after_secs(10).await;
    }
}

fn draw_text<D>(display: &mut D, text: &str, right: i32, y: i32) -> Result<(), D::Error>
where
    D: DrawTarget<Color = Rgb565>,
{
    let font = FontRenderer::new::<u8g2_fonts::fonts::u8g2_font_logisoso58_tf>();

    font.render_aligned(
        text,
        Point::new(right, y + 8),
        VerticalPosition::Center,
        HorizontalAlignment::Center,
        FontColor::Transparent(Rgb565::CSS_GHOST_WHITE),
        display,
    )
    .ok();

    Ok(())
}

#[allow(unused)]
fn draw_line<D>(display: &mut D, from: Point, to: Point)
where
    D: DrawTarget<Color = Rgb565>,
{
    Line::new(from, to)
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::CSS_LIGHT_GRAY, 2))
        .draw(display)
        .ok();
}

#[allow(unused)]
fn draw_point<D>(display: &mut D, center: DisplayPoint)
where
    D: DrawTarget<Color = Rgb565>,
{
    Circle::with_center(center.into(), 4)
        .into_styled(PrimitiveStyle::with_fill(Rgb565::new(0xF7, 0x28, 0xAD)))
        .draw(display)
        .ok();
}
