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
mod serial;
use console::{Command, Console};
use serial::SerialHello;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(Config::default());
    let boot = Instant::now();
    let serial = SerialHello::new(boot);

    let mut console = Console::new(peripherals.USB_DEVICE);
    let mut backlight = Output::new(peripherals.GPIO15, Level::High, OutputConfig::default());

    serial.boot_banner();
    println!("P1 heartbeat: toggling BL on GPIO15");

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
