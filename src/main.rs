#![no_std]
#![no_main]

esp_bootloader_esp_idf::esp_app_desc!();

use esp_hal::{main, Config};
use esp_println::println;

use esp_backtrace as _;

#[main]
fn main() -> ! {
    let _peripherals = esp_hal::init(Config::default());

    println!("M0 boot: no_std idle loop");

    loop {
        core::hint::spin_loop();
    }
}
