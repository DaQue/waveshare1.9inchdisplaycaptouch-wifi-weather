#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    Config,
    gpio::{Level, Output, OutputConfig},
    main,
    system::software_reset,
    time::{Duration, Instant},
};
use esp_println::println;

mod console;
mod display;
mod serial;
mod ui;
use console::{Command, Console};
use display::Display;
use serial::SerialHello;
use ui::draw_display_ok;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(Config::default());
    let boot = Instant::now();
    let serial = SerialHello::new(boot);

    let mut console = Console::new(peripherals.USB_DEVICE);
    let mut backlight = Output::new(peripherals.GPIO15, Level::High, OutputConfig::default());
    let mut display = Display::new(
        peripherals.SPI2,
        peripherals.GPIO5,
        peripherals.GPIO4,
        peripherals.GPIO7,
        peripherals.GPIO6,
        peripherals.GPIO14,
    );
    display.init();
    display.fill_rgb565(0x07E0); // green
    draw_display_ok(&mut display);

    serial.boot_banner();
    println!("P4 display: solid fill green");

    let mut tick: u32 = 0;

    loop {
        tick = tick.wrapping_add(1);
        backlight.toggle();

        let state = if backlight.is_set_high() { "on" } else { "off" };
        println!("[HB {:06}] backlight {}", tick, state);

        if tick.is_multiple_of(2) {
            serial.log_uptime(tick / 2);
        }

        if let Some(Command::Reboot) = console.poll() {
            println!("[CMD] rebooting...");
            software_reset();
        }

        delay(Duration::from_millis(500));
    }
}

fn delay(duration: Duration) {
    let start = Instant::now();

    while start.elapsed() < duration {}
}
