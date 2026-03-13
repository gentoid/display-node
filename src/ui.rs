use defmt::warn;
use embassy_executor::task;
use embassy_time::Timer;
use embedded_graphics::{
    Drawable,
    mono_font::MonoTextStyle,
    pixelcolor::Rgb565,
    prelude::{DrawTarget, Point, RgbColor},
    text::Text,
};
use profont::PROFONT_18_POINT;

use crate::Display;

#[task]
pub async fn task(mut display: Display) -> ! {
    let mut temp = 0.0;

    loop {
        display.clear_screen(34556).unwrap();
        if let Err(_err) = draw_temp(&mut display, temp) {
            warn!("Error while drawing temp");
        };
        temp += 1.1;
        Timer::after_millis(500).await;
    }
}

fn draw_temp<D>(display: &mut D, temp: f32) -> Result<(), D::Error>
where
    D: DrawTarget<Color = Rgb565>,
{
    let style = MonoTextStyle::new(&PROFONT_18_POINT, Rgb565::BLUE);
    let text = format!("Temp: {temp:.1}");

    Text::new(&text, Point::new(10, 40), style).draw(display)?;

    Ok(())
}
