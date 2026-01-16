#![allow(dead_code)]
//! Serial helpers for boot/uptime logging (Phase 2 scaffold).
//! Not yet wired into `main`.

use esp_hal::time::Instant;
use esp_println::println;

pub struct SerialHello {
    boot: Instant,
}

impl SerialHello {
    pub fn new(boot: Instant) -> Self {
        Self { boot }
    }

    /// Print a one-shot boot banner; keep output minimal for bring-up.
    pub fn boot_banner(&self) {
        println!("[BOOT] hello");
    }

    /// Log uptime in seconds; to be called from a 1 Hz ticker.
    pub fn log_uptime(&self, tick: u32) {
        let secs = self.boot.elapsed().as_secs();
        println!("[UP {:06}] {}s", tick, secs);
    }
}
