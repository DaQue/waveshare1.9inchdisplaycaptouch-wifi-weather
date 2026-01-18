//! Minimal touch UI for Phase 7: up/down buttons with a counter.

use embedded_graphics::{
    mono_font::{MonoFont, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, PrimitiveStyleBuilder, Rectangle, RoundedRectangle},
    text::{Baseline, Text},
};

use crate::display::Display;
use crate::fonts::{INTER_24, INTER_32, INTER_48};
use crate::weather::WeatherSample;
use heapless::String;

pub const BG_COLOR: Rgb565 = Rgb565::BLACK;
const TOP_BAR: Rgb565 = Rgb565::BLACK;
const CARD_BG: Rgb565 = rgb565(0x2B, 0x2B, 0x2B);
const CARD_STROKE: Rgb565 = rgb565(0x3A, 0x3A, 0x3A);
const TEXT_PRIMARY: Rgb565 = rgb565(0xF2, 0xF2, 0xF2);
const TEXT_SECONDARY: Rgb565 = rgb565(0xB6, 0xB6, 0xB6);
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

    draw_top_bar(display, time);

    let temp_style = MonoTextStyle::new(&INTER_48, TEXT_PRIMARY);
    let mut temp_buf: String<16> = String::new();
    if let Some(sample) = weather {
        let _ = core::fmt::write(&mut temp_buf, format_args!("{:.1}F", sample.temp_f));
    } else {
        let _ = temp_buf.push_str("--.-F");
    }
    let _ = Text::with_baseline(
        temp_buf.as_str(),
        Point::new(12, 30),
        temp_style,
        Baseline::Top,
    )
    .draw(display);

    let cond_style = MonoTextStyle::new(&INTER_24, TEXT_PRIMARY);
    let cond_text = if let Some(sample) = weather {
        sample.condition.as_str()
    } else {
        "N/A"
    };
    let _ = Text::with_baseline(
        cond_text,
        Point::new(16, 84),
        cond_style,
        Baseline::Top,
    )
    .draw(display);

    draw_info_cards(display, weather);
    draw_bottom_strip(display, weather);
}

pub fn draw_forecast_screen(display: &mut Display<'_>, time: Option<TimeParts>) {
    let bg = Rectangle::new(Point::new(0, 0), Size::new(SCREEN_W as u32, SCREEN_H as u32))
        .into_styled(PrimitiveStyle::with_fill(BG_COLOR));
    let _ = bg.draw(display);

    draw_top_bar(display, time);

    let title_style = MonoTextStyle::new(&INTER_24, TEXT_PRIMARY);
    let _ = Text::with_baseline("FORECAST", Point::new(12, 30), title_style, Baseline::Top)
        .draw(display);

    let card_style = PrimitiveStyleBuilder::new()
        .fill_color(CARD_BG)
        .stroke_color(CARD_STROKE)
        .stroke_width(1)
        .build();
    let time_style = MonoTextStyle::new(&INTER_24, TEXT_SECONDARY);
    let temp_style = MonoTextStyle::new(&INTER_24, TEXT_PRIMARY);

    let hours = ["12", "3", "6", "9"];
    let ampm = ["P", "P", "P", "P"];
    let temps = ["74F", "75F", "70F", "66F"];
    let mut x = 10;
    for idx in 0..4 {
        let rect = RoundedRectangle::with_equal_corners(
            Rectangle::new(Point::new(x, 62), Size::new(70, 94)),
            Size::new(6, 6),
        );
        let _ = rect.into_styled(card_style).draw(display);
        let _ = Text::with_baseline(
            hours[idx],
            Point::new(x + 6, 68),
            time_style,
            Baseline::Top,
        )
        .draw(display);
        let _ = Text::with_baseline(
            ampm[idx],
            Point::new(x + 6, 92),
            time_style,
            Baseline::Top,
        )
        .draw(display);
        let _ = Text::with_baseline(
            temps[idx],
            Point::new(x + 6, 122),
            temp_style,
            Baseline::Top,
        )
        .draw(display);
        x += 76;
    }
}

pub fn draw_time(display: &mut Display<'_>, time: Option<TimeParts>) {
    draw_top_bar(display, time);
}

fn draw_top_bar(display: &mut Display<'_>, time: Option<TimeParts>) {
    let bar = Rectangle::new(Point::new(0, 0), Size::new(320, 24))
        .into_styled(PrimitiveStyle::with_fill(TOP_BAR));
    let _ = bar.draw(display);

    let left_style = MonoTextStyle::new(&INTER_24, TEXT_PRIMARY);
    let _ = Text::with_baseline("STC", Point::new(8, 2), left_style, Baseline::Top)
        .draw(display);

    let mut buf: String<16> = String::new();
    if let Some(parts) = time {
        let _ = core::fmt::write(&mut buf, format_args!("{:02}:{:02}", parts.hour, parts.min));
    } else {
        let _ = buf.push_str("--:--");
    }
    let time_style = MonoTextStyle::new(&INTER_24, TEXT_PRIMARY);
    let _ = Text::with_baseline(
        buf.as_str(),
        Point::new(120, 2),
        time_style,
        Baseline::Top,
    )
    .draw(display);
}

fn draw_info_cards(display: &mut Display<'_>, weather: Option<&WeatherSample>) {
    let card_style = PrimitiveStyleBuilder::new()
        .fill_color(CARD_BG)
        .stroke_color(CARD_STROKE)
        .stroke_width(1)
        .build();
    let label_style = MonoTextStyle::new(&INTER_24, TEXT_SECONDARY);
    let value_style = MonoTextStyle::new(&INTER_24, TEXT_PRIMARY);

    let mut wind_buf: String<16> = String::new();
    let mut hum_buf: String<16> = String::new();
    let cards = [
        ("Wind", weather.map(|w| format_val(&mut wind_buf, w.wind_mph, "mph"))),
        ("Hum", weather.map(|w| format_pct(&mut hum_buf, w.humidity))),
        ("Press", None),
    ];

    let mut y = 32;
    for (label, value) in cards {
        let rect = RoundedRectangle::with_equal_corners(
            Rectangle::new(Point::new(172, y), Size::new(136, 30)),
            Size::new(6, 6),
        );
        let _ = rect.into_styled(card_style).draw(display);
        let _ = Text::with_baseline(label, Point::new(180, y + 2), label_style, Baseline::Top)
            .draw(display);
        let val = value.unwrap_or("--");
        let _ = Text::with_baseline(val, Point::new(180, y + 16), value_style, Baseline::Top)
            .draw(display);
        y += 36;
    }
}

fn draw_bottom_strip(display: &mut Display<'_>, weather: Option<&WeatherSample>) {
    let strip_top = 124;
    let strip = Rectangle::new(Point::new(0, strip_top), Size::new(320, 44))
        .into_styled(PrimitiveStyle::with_fill(TOP_BAR));
    let _ = strip.draw(display);

    let card_style = PrimitiveStyleBuilder::new()
        .fill_color(CARD_BG)
        .stroke_color(CARD_STROKE)
        .stroke_width(1)
        .build();
    let label_style = MonoTextStyle::new(&INTER_24, TEXT_SECONDARY);
    let temp_style = MonoTextStyle::new(&INTER_24, TEXT_PRIMARY);

    let labels = ["Now", "8A", "10A", "12P"];
    let mut now_buf: String<16> = String::new();
    let now_temp = if let Some(sample) = weather {
        let _ = core::fmt::write(&mut now_buf, format_args!("{:.0}F", sample.temp_f));
        now_buf.as_str()
    } else {
        "--"
    };

    let mut x = 10;
    for idx in 0..4 {
        let rect = RoundedRectangle::with_equal_corners(
            Rectangle::new(Point::new(x, strip_top + 4), Size::new(70, 36)),
            Size::new(6, 6),
        );
        let _ = rect.into_styled(card_style).draw(display);
        let _ = Text::with_baseline(
            labels[idx],
            Point::new(x + 6, strip_top + 6),
            label_style,
            Baseline::Top,
        )
        .draw(display);
        let temp_text = match idx {
            0 => now_temp,
            1 => "31F",
            2 => "36F",
            _ => "34F",
        };
        let _ = Text::with_baseline(
            temp_text,
            Point::new(x + 6, strip_top + 20),
            temp_style,
            Baseline::Top,
        )
        .draw(display);
        x += 76;
    }
}

fn format_val<'a>(buf: &'a mut String<16>, value: f32, unit: &str) -> &'a str {
    buf.clear();
    let _ = core::fmt::write(buf, format_args!("{:.0}{}", value, unit));
    buf.as_str()
}

fn format_pct<'a>(buf: &'a mut String<16>, value: i32) -> &'a str {
    buf.clear();
    let _ = core::fmt::write(buf, format_args!("{}%", value));
    buf.as_str()
}

fn centered_text_point(area: Rectangle, text: &str, font: &MonoFont) -> Point {
    let text_w = text_width(text, font);
    let x = area.top_left.x + ((area.size.width as i32 - text_w) / 2);
    let y = area.top_left.y + (area.size.height as i32 / 2);
    Point::new(x, y)
}

fn text_width(text: &str, font: &MonoFont) -> i32 {
    let len = text.chars().count() as i32;
    if len == 0 {
        return 0;
    }
    let spacing = font.character_spacing as i32;
    (font.character_size.width as i32 * len) + (spacing * (len - 1))
}

const fn rgb565(r: u8, g: u8, b: u8) -> Rgb565 {
    Rgb565::new(r >> 3, g >> 2, b >> 3)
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
