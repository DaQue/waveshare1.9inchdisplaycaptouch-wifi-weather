#![no_std]
#![no_main]

#[cfg(feature = "wifi")]
extern crate alloc;

use embedded_graphics::{
    mono_font::ascii::FONT_6X10,
    mono_font::MonoTextStyle,
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::{Baseline, Text},
};
use esp_backtrace as _;
use esp_hal::{
    Config,
    gpio::{Level, Output, OutputConfig},
    main,
    system::software_reset,
    time::{Duration, Instant},
};
#[cfg(feature = "wifi")]
use esp_hal::{interrupt::software::SoftwareInterruptControl, timer::timg::TimerGroup};
use esp_println::println;

mod console;
mod display;
mod fonts;
mod serial;
mod touch;
mod time;
mod ui;
mod weather;
mod wifi;
use console::{Command, Console};
use display::Display;
use serial::SerialHello;
use touch::TouchBus;
use ui::{BG_COLOR, TimeParts, draw_forecast_screen, draw_time, draw_weather_screen};
use wifi::{start_phase8_scan, tz_offset_secs};

#[cfg(feature = "wifi")]
use esp_alloc as _;

esp_bootloader_esp_idf::esp_app_desc!();

const DISPLAY_TEST_MODE: bool = false;

#[derive(Copy, Clone, PartialEq)]
enum AppScreen {
    Weather,
    Forecast,
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(Config::default());
    let boot = Instant::now();
    let serial = SerialHello::new(boot);

    let mut console = Console::new(peripherals.USB_DEVICE);
    let backlight = Output::new(peripherals.GPIO15, Level::Low, OutputConfig::default());
    let mut display = Display::new(
        peripherals.SPI2,
        peripherals.GPIO5,
        peripherals.GPIO4,
        peripherals.GPIO7,
        peripherals.GPIO6,
        peripherals.GPIO14,
    );
    display.init();
    display.fill_rgb565(BG_COLOR.into_storage());
    if DISPLAY_TEST_MODE {
        run_display_test(&mut display);
        loop {
            delay(Duration::from_millis(500));
        }
    }

    // Phase 6A: I2C scan on touch/IMU bus (GPIO18 SDA, GPIO8 SCL).
    let mut touch_bus = TouchBus::new(
        peripherals.I2C0,
        peripherals.GPIO18, // SDA
        peripherals.GPIO8,  // SCL
        None,
    );
    touch_bus.scan();
    match touch_bus.chip_id() {
        Some(id) => println!("[TOUCH] CST816 chip id: 0x{:02X}", id),
        None => println!("[TOUCH] CST816 chip id read failed"),
    }

    #[cfg(feature = "wifi")]
    let snapshot = {
        esp_alloc::heap_allocator!(size: 96 * 1024);
        let timg0 = TimerGroup::new(peripherals.TIMG0);
        let sw = SoftwareInterruptControl::new(peripherals.SW_INTERRUPT);
        esp_rtos::start(timg0.timer0, sw.software_interrupt0);
        start_phase8_scan(peripherals.WIFI)
    };
    #[cfg(not(feature = "wifi"))]
    let snapshot = start_phase8_scan();

    let tz_offset = tz_offset_secs();
    let mut local_unix = snapshot.unix_time.map(|unix| time::apply_offset(unix, tz_offset));
    let initial_time = local_unix.map(|unix| {
        let (h, m, _) = time::hms_from_unix(unix);
        TimeParts { hour: h, min: m }
    });
    let mut screen = AppScreen::Weather;
    draw_weather_screen(&mut display, snapshot.weather.as_ref(), initial_time);
    serial.boot_banner();
    println!("P4 display: solid fill green");

    let mut elapsed_ms: u32 = 0;
    let mut hb_count: u32 = 0;
    let mut uptime_s: u32 = 0;
    let mut next_hb_ms: u32 = 500;
    let mut next_uptime_ms: u32 = 1_000;

    let mut next_clock_ms: u32 = 1_000;
    let mut next_screen_ms: u32 = 5_000;

    loop {
        if elapsed_ms >= next_screen_ms {
            screen = match screen {
                AppScreen::Weather => {
                    let current_time = local_unix.map(|unix| {
                        let (h, m, _) = time::hms_from_unix(unix);
                        TimeParts { hour: h, min: m }
                    });
                    draw_forecast_screen(&mut display, current_time);
                    AppScreen::Forecast
                }
                AppScreen::Forecast => {
                    let current_time = local_unix.map(|unix| {
                        let (h, m, _) = time::hms_from_unix(unix);
                        TimeParts { hour: h, min: m }
                    });
                    draw_weather_screen(&mut display, snapshot.weather.as_ref(), current_time);
                    AppScreen::Weather
                }
            };
            next_screen_ms = next_screen_ms.saturating_add(5_000);
        }

        if let Some(unix) = local_unix.as_mut() {
            if elapsed_ms >= next_clock_ms {
                *unix += 1;
                let (h, m, _) = time::hms_from_unix(*unix);
                if screen == AppScreen::Weather {
                    draw_time(&mut display, Some(TimeParts { hour: h, min: m }));
                }
                next_clock_ms = next_clock_ms.saturating_add(1_000);
            }
        }

        if elapsed_ms >= next_hb_ms {
            hb_count = hb_count.wrapping_add(1);
            let state = if backlight.is_set_low() { "on" } else { "off" };
            println!("[HB {:06}] backlight {}", hb_count, state);
            next_hb_ms = next_hb_ms.saturating_add(500);
        }

        if elapsed_ms >= next_uptime_ms {
            uptime_s = uptime_s.wrapping_add(1);
            serial.log_uptime(uptime_s);
            let step_ms = if uptime_s >= 10 { 5_000 } else { 1_000 };
            next_uptime_ms = next_uptime_ms.saturating_add(step_ms);
        }

        if let Some(Command::Reboot) = console.poll() {
            println!("[CMD] rebooting...");
            software_reset();
        }

        delay(Duration::from_millis(50));
        elapsed_ms = elapsed_ms.wrapping_add(50);
    }
}

fn delay(duration: Duration) {
    let start = Instant::now();

    while start.elapsed() < duration {}
}

fn run_display_test(display: &mut Display<'_>) {
    let colors = [
        Rgb565::BLACK,
        Rgb565::WHITE,
        Rgb565::RED,
        Rgb565::GREEN,
        Rgb565::BLUE,
    ];
    for color in colors {
        display.fill_rgb565(color.into_storage());
        delay(Duration::from_millis(400));
    }

    let size = display.size();
    // Coarse checkerboard (fast) so we can see orientation clearly.
    let tile: i32 = 20;
    for y in (0..size.height as i32).step_by(tile as usize) {
        for x in (0..size.width as i32).step_by(tile as usize) {
            let on = ((x / tile + y / tile) & 1) == 0;
            let color = if on { Rgb565::WHITE } else { Rgb565::BLACK };
            let rect = Rectangle::new(Point::new(x, y), Size::new(tile as u32, tile as u32))
                .into_styled(PrimitiveStyle::with_fill(color));
            let _ = rect.draw(display);
        }
    }
    delay(Duration::from_millis(400));

    let bg = Rectangle::new(Point::new(0, 0), size)
        .into_styled(PrimitiveStyle::with_fill(Rgb565::BLACK));
    let _ = bg.draw(display);
    let style = MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE);
    // Corner markers to verify orientation.
    let tl = Rectangle::new(Point::new(0, 0), Size::new(8, 8))
        .into_styled(PrimitiveStyle::with_fill(Rgb565::RED));
    let tr = Rectangle::new(Point::new(size.width as i32 - 8, 0), Size::new(8, 8))
        .into_styled(PrimitiveStyle::with_fill(Rgb565::GREEN));
    let bl = Rectangle::new(Point::new(0, size.height as i32 - 8), Size::new(8, 8))
        .into_styled(PrimitiveStyle::with_fill(Rgb565::BLUE));
    let br = Rectangle::new(
        Point::new(size.width as i32 - 8, size.height as i32 - 8),
        Size::new(8, 8),
    )
    .into_styled(PrimitiveStyle::with_fill(Rgb565::WHITE));
    let _ = tl.draw(display);
    let _ = tr.draw(display);
    let _ = bl.draw(display);
    let _ = br.draw(display);
    let _ = Text::with_baseline(
        "0123456789",
        Point::new(16, 16),
        style,
        Baseline::Top,
    )
    .draw(display);
}
