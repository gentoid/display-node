use defmt::warn;
use embassy_executor::task;
use embassy_time::Timer;
use embedded_graphics::{
    Drawable,
    mono_font::MonoTextStyle,
    pixelcolor::Rgb565,
    prelude::{DrawTarget, Point, Primitive, RgbColor, WebColors},
    primitives::{Circle, Line, PrimitiveStyle},
    text::Text,
};
use profont::PROFONT_18_POINT;

use crate::{
    Display,
    touch::{DisplayPoint, TOUCH_POINTS},
};

#[task]
pub async fn task(mut display: Display) -> ! {
    display.clear_screen(0).unwrap();
    // let mut temp = 0.0;

    // loop {
    //     display.clear_screen(34556).unwrap();
    //     if let Err(_err) = draw_temp(&mut display, temp) {
    //         warn!("Error while drawing temp");
    //     };
    //     temp += 1.1;
    //     Timer::after_millis(500).await;
    // }

    let mut x = -1;

    loop {
        if x > 320 {
            break;
        }

        draw_line(&mut display, Point::new(x, 0), Point::new(x, 240));
        
        x +=40;
    }

    let mut y = 0;

    loop {
        if y > 240 {
            break;
        }

        draw_line(&mut display, Point::new(0, y), Point::new(320, y));
        
        y += 40;
    }

    loop {
        let point = TOUCH_POINTS.receive().await;
        draw_point(&mut display, point);
    }
}

// fn draw_temp<D>(display: &mut D, temp: f32) -> Result<(), D::Error>
// where
//     D: DrawTarget<Color = Rgb565>,
// {
//     let style = MonoTextStyle::new(&PROFONT_18_POINT, Rgb565::BLUE);
//     let text = format!("Temp: {temp:.1}");

//     Text::new(&text, Point::new(10, 40), style).draw(display)?;

//     Ok(())
// }

fn draw_line<D>(display: &mut D, from: Point, to: Point)
where
    D: DrawTarget<Color = Rgb565>, {

    Line::new(from, to)
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::CSS_LIGHT_BLUE, 2))
        .draw(display)
        .ok();
}

pub fn draw_point<D>(display: &mut D, center: DisplayPoint)
where
    D: DrawTarget<Color = Rgb565>,
{
    Circle::with_center(center.into(), 4)
        .into_styled(PrimitiveStyle::with_fill(Rgb565::new(0xF7, 0x28, 0xAD)))
        .draw(display)
        .ok();
}
