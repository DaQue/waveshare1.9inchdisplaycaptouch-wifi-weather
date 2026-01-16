#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    Config,
    gpio::{Level, Output, OutputConfig},
    main,
    time::{Duration, Instant},
};
use esp_println::println;

mod serial;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(Config::default());

    let mut backlight = Output::new(peripherals.GPIO15, Level::High, OutputConfig::default());

    println!("P1 heartbeat: toggling BL on GPIO15");

    let mut tick: u32 = 0;

    loop {
        tick = tick.wrapping_add(1);
        backlight.toggle();

        let state = if backlight.is_set_high() { "on" } else { "off" };
        println!("[HB {:06}] backlight {}", tick, state);

        delay(Duration::from_millis(500));
    }
}

fn delay(duration: Duration) {
    let start = Instant::now();

    while start.elapsed() < duration {}
}
