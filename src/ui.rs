//! Minimal embedded-graphics test for Phase 5.

use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_10X20},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{Line, PrimitiveStyle, Rectangle, RoundedRectangle},
    text::{Baseline, Text},
};

use crate::display::Display;

pub fn draw_display_ok(display: &mut Display<'_>) {
    // green background already filled; draw a simple frame and text.
    let border = Rectangle::new(Point::new(0, 0), Size::new(169, 319))
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::WHITE, 2));
    let text_style = MonoTextStyle::new(&FONT_10X20, Rgb565::BLACK);

    let red_btn = RoundedRectangle::with_equal_corners(
        Rectangle::new(Point::new(8, 16), Size::new(90, 50)),
        Size::new(12, 12),
    )
    .into_styled(PrimitiveStyle::with_fill(Rgb565::RED));

    let blue_btn = Rectangle::new(Point::new(72, 254), Size::new(90, 50))
        .into_styled(PrimitiveStyle::with_fill(Rgb565::BLUE));

    let diagonal = Line::new(Point::new(0, 319), Point::new(169, 0))
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::BLACK, 8));

    let _ = border.draw(display);
    let _ = red_btn.draw(display);
    let _ = blue_btn.draw(display);
    let _ = diagonal.draw(display);
    let _ = Text::with_baseline(
        "DISPLAY OK",
        Point::new(24, 160),
        text_style,
        Baseline::Middle,
    )
    .draw(display);
}
