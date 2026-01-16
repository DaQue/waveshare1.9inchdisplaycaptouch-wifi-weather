//! Minimal embedded-graphics test for Phase 5.

use embedded_graphics::{
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};

use crate::display::Display;

pub fn draw_display_ok(display: &mut Display<'_>) {
    // green background already filled; draw a simple frame and text.
    let border = Rectangle::new(Point::new(0, 0), Size::new(169, 319))
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::WHITE, 2));
    let text_style_small = MonoTextStyle::new(&FONT_6X10, Rgb565::BLACK);

    let btn_style = PrimitiveStyle::with_fill(Rgb565::new(0x10, 0x20, 0x10));
    let btn1 = Rectangle::new(Point::new(12, 20), Size::new(80, 40)).into_styled(btn_style);
    let btn2 = Rectangle::new(Point::new(77, 260), Size::new(80, 40)).into_styled(btn_style);

    let _ = border.draw(display);
    let _ = btn1.draw(display);
    let _ = btn2.draw(display);
    let _ = Text::with_baseline(
        "DISPLAY OK",
        Point::new(30, 160),
        text_style_small,
        Baseline::Middle,
    )
    .draw(display);
}
