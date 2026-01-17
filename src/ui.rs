//! Minimal touch UI for Phase 7: up/down buttons with a counter.

use embedded_graphics::{
    mono_font::{MonoFont, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle, RoundedRectangle},
    text::{Baseline, Text},
};

use crate::display::Display;
use crate::fonts::{INTER_24, INTER_32, INTER_48};
use crate::weather::WeatherSample;
use heapless::String;

pub const BG_COLOR: Rgb565 = Rgb565::new(0, 63, 0); // matches 0x07E0 fill
const SCREEN_W: i32 = 320;
const SCREEN_H: i32 = 170;

pub struct TimeParts {
    pub hour: u32,
    pub min: u32,
}

pub fn up_hitbox() -> (i32, i32, u32, u32) {
    (12, 24, 146, 88)
}

pub fn down_hitbox() -> (i32, i32, u32, u32) {
    (12, 208, 146, 88)
}

fn rect_from_hitbox(hitbox: (i32, i32, u32, u32)) -> Rectangle {
    Rectangle::new(
        Point::new(hitbox.0, hitbox.1),
        Size::new(hitbox.2, hitbox.3),
    )
}

fn up_rect() -> Rectangle {
    rect_from_hitbox(up_hitbox())
}

fn down_rect() -> Rectangle {
    rect_from_hitbox(down_hitbox())
}

fn counter_area() -> Rectangle {
    Rectangle::new(Point::new(20, 140), Size::new(130, 40))
}

pub fn draw_display_ok(display: &mut Display<'_>) {
    // Static UI: border + up/down buttons.
    let border = Rectangle::new(Point::new(0, 0), Size::new(169, 319))
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::WHITE, 2));
    let text_style = MonoTextStyle::new(&INTER_24, Rgb565::WHITE);

    let up_button = RoundedRectangle::with_equal_corners(up_rect(), Size::new(12, 12))
        .into_styled(PrimitiveStyle::with_fill(Rgb565::BLUE));

    let down_button = RoundedRectangle::with_equal_corners(down_rect(), Size::new(12, 12))
        .into_styled(PrimitiveStyle::with_fill(Rgb565::RED));

    let _ = border.draw(display);
    let _ = up_button.draw(display);
    let _ = down_button.draw(display);
    let _ = Text::with_baseline(
        "UP",
        centered_text_point(up_rect(), "UP", &INTER_24),
        text_style,
        Baseline::Middle,
    )
    .draw(display);
    let _ = Text::with_baseline(
        "DOWN",
        centered_text_point(down_rect(), "DOWN", &INTER_24),
        text_style,
        Baseline::Middle,
    )
    .draw(display);
}

pub fn draw_counter(display: &mut Display<'_>, value: i32) {
    let area = counter_area();
    let bg = area.into_styled(PrimitiveStyle::with_fill(BG_COLOR));
    let _ = bg.draw(display);

    let mut buf = [0u8; 12];
    let text = int_to_str(value, &mut buf);
    let text_style = MonoTextStyle::new(&INTER_32, Rgb565::BLACK);
    let _ = Text::with_baseline(
        text,
        centered_text_point(area, text, &INTER_32),
        text_style,
        Baseline::Middle,
    )
    .draw(display);
}

pub fn draw_weather_screen(
    display: &mut Display<'_>,
    weather: Option<&WeatherSample>,
    time: Option<TimeParts>,
) {
    let bg = Rectangle::new(Point::new(0, 0), Size::new(SCREEN_W as u32, SCREEN_H as u32))
        .into_styled(PrimitiveStyle::with_fill(BG_COLOR));
    let _ = bg.draw(display);

    let temp_style = MonoTextStyle::new(&INTER_48, Rgb565::WHITE);
    let detail_style = MonoTextStyle::new(&INTER_24, Rgb565::WHITE);

    let mut temp_buf: String<16> = String::new();
    if let Some(sample) = weather {
        let _ = core::fmt::write(&mut temp_buf, format_args!("{:.1}F", sample.temp_f));
    } else {
        let _ = temp_buf.push_str("--.-F");
    }
    let _ = Text::with_baseline(
        temp_buf.as_str(),
        Point::new(8, 6),
        temp_style,
        Baseline::Top,
    )
    .draw(display);

    draw_time(display, time);

    let mut line_y = 68;
    let line_step = 24;
    if let Some(sample) = weather {
        let mut buf: String<32> = String::new();
        let _ = core::fmt::write(&mut buf, format_args!("COND {}", sample.condition));
        let (line1, line2) = wrap_text(&buf, 20);
        let _ = Text::with_baseline(
            line1,
            Point::new(8, line_y),
            detail_style,
            Baseline::Top,
        )
        .draw(display);
        line_y += line_step;
        if let Some(line2) = line2 {
            let _ = Text::with_baseline(
                line2,
                Point::new(8, line_y),
                detail_style,
                Baseline::Top,
            )
            .draw(display);
            line_y += line_step;
        }

        buf.clear();
        let _ = core::fmt::write(&mut buf, format_args!("FEELS {:.1}F", sample.feels_like_f));
        let _ = Text::with_baseline(
            buf.as_str(),
            Point::new(8, line_y),
            detail_style,
            Baseline::Top,
        )
        .draw(display);
        line_y += line_step;

        buf.clear();
        let _ = core::fmt::write(&mut buf, format_args!("HUM {}%", sample.humidity));
        let _ = Text::with_baseline(
            buf.as_str(),
            Point::new(8, line_y),
            detail_style,
            Baseline::Top,
        )
        .draw(display);
        line_y += line_step;

        buf.clear();
        let _ = core::fmt::write(
            &mut buf,
            format_args!("WIND {:.1}MPH {}DEG", sample.wind_mph, sample.wind_deg),
        );
        let _ = Text::with_baseline(
            buf.as_str(),
            Point::new(8, line_y),
            detail_style,
            Baseline::Top,
        )
        .draw(display);
    } else {
        let _ = Text::with_baseline(
            "WEATHER N/A",
            Point::new(8, line_y),
            detail_style,
            Baseline::Top,
        )
        .draw(display);
    }
}

pub fn draw_forecast_screen(display: &mut Display<'_>) {
    let bg = Rectangle::new(Point::new(0, 0), Size::new(SCREEN_W as u32, SCREEN_H as u32))
        .into_styled(PrimitiveStyle::with_fill(BG_COLOR));
    let _ = bg.draw(display);

    let title_style = MonoTextStyle::new(&INTER_24, Rgb565::WHITE);
    let time_style = MonoTextStyle::new(&INTER_24, Rgb565::WHITE);
    let temp_style = MonoTextStyle::new(&INTER_32, Rgb565::WHITE);

    let _ = Text::with_baseline("FORECAST", Point::new(12, 6), title_style, Baseline::Top)
        .draw(display);

    let card_y: i32 = 40;
    let card_w: i32 = 70;
    let card_h: i32 = 110;
    let gap: i32 = 6;
    let mut x: i32 = 10;
    let card_fill = PrimitiveStyle::with_fill(Rgb565::new(6, 6, 10));

    let hours = ["12", "3", "6", "9"];
    let ampm = ["PM", "PM", "PM", "PM"];
    let temps = ["74", "75", "70", "66"];

    for idx in 0..4 {
        let card = RoundedRectangle::with_equal_corners(
            Rectangle::new(
                Point::new(x, card_y),
                Size::new(card_w as u32, card_h as u32),
            ),
            Size::new(8, 8),
        )
        .into_styled(card_fill);
        let _ = card.draw(display);

        let hour_point = centered_text_point(
            Rectangle::new(Point::new(x, card_y + 6), Size::new(card_w as u32, 24)),
            hours[idx],
            &INTER_24,
        );
        let _ = Text::with_baseline(hours[idx], hour_point, time_style, Baseline::Top)
            .draw(display);

        let ampm_point = centered_text_point(
            Rectangle::new(Point::new(x, card_y + 28), Size::new(card_w as u32, 24)),
            ampm[idx],
            &INTER_24,
        );
        let _ = Text::with_baseline(ampm[idx], ampm_point, time_style, Baseline::Top)
            .draw(display);

        let temp_point = centered_text_point(
            Rectangle::new(
                Point::new(x, card_y + card_h - 38),
                Size::new(card_w as u32, 32),
            ),
            temps[idx],
            &INTER_32,
        );
        let _ = Text::with_baseline(temps[idx], temp_point, temp_style, Baseline::Top)
            .draw(display);

        x += card_w + gap;
    }
}

pub fn draw_time(display: &mut Display<'_>, time: Option<TimeParts>) {
    let area = time_area();
    let bg = area.into_styled(PrimitiveStyle::with_fill(BG_COLOR));
    let _ = bg.draw(display);

    let mut buf: String<16> = String::new();
    if let Some(parts) = time {
        let _ = core::fmt::write(&mut buf, format_args!("{:02}:{:02}", parts.hour, parts.min));
    } else {
        let _ = buf.push_str("--:--");
    }
    let style = MonoTextStyle::new(&INTER_24, Rgb565::WHITE);
    let _ = Text::with_baseline(
        buf.as_str(),
        right_aligned_point(
            area.top_left.x + area.size.width as i32,
            area.top_left.y,
            buf.as_str(),
            &INTER_24,
        ),
        style,
        Baseline::Top,
    )
    .draw(display);
}

fn centered_text_point(area: Rectangle, text: &str, font: &MonoFont) -> Point {
    let text_w = text_width(text, font);
    let x = area.top_left.x + ((area.size.width as i32 - text_w) / 2);
    let y = area.top_left.y + (area.size.height as i32 / 2);
    Point::new(x, y)
}

fn right_aligned_point(x_right: i32, y: i32, text: &str, font: &MonoFont) -> Point {
    let text_w = text_width(text, font);
    Point::new(x_right - text_w, y)
}

fn text_width(text: &str, font: &MonoFont) -> i32 {
    let len = text.chars().count() as i32;
    if len == 0 {
        return 0;
    }
    let spacing = font.character_spacing as i32;
    (font.character_size.width as i32 * len) + (spacing * (len - 1))
}

fn temp_area() -> Rectangle {
    Rectangle::new(Point::new(0, 4), Size::new(SCREEN_W as u32, 56))
}

fn time_area() -> Rectangle {
    Rectangle::new(Point::new(172, 6), Size::new(140, 24))
}

fn wrap_text<'a>(text: &'a str, max_chars: usize) -> (&'a str, Option<&'a str>) {
    if text.len() <= max_chars {
        return (text, None);
    }
    let bytes = text.as_bytes();
    let mut split = max_chars;
    for idx in (0..max_chars).rev() {
        if bytes[idx] == b' ' {
            split = idx;
            break;
        }
    }
    if split == 0 {
        split = max_chars;
    }
    let first = text[..split].trim_end();
    let second = text[split..].trim_start();
    (first, Some(second))
}

fn int_to_str(value: i32, buf: &mut [u8; 12]) -> &str {
    let mut idx = buf.len();
    let mut n = value;
    let negative = n < 0;
    if negative {
        n = -n;
    }
    let mut n = n as u32;
    if n == 0 {
        idx -= 1;
        buf[idx] = b'0';
    } else {
        while n > 0 && idx > 0 {
            let digit = (n % 10) as u8;
            idx -= 1;
            buf[idx] = b'0' + digit;
            n /= 10;
        }
    }
    if negative && idx > 0 {
        idx -= 1;
        buf[idx] = b'-';
    }
    core::str::from_utf8(&buf[idx..]).unwrap_or("ERR")
}
