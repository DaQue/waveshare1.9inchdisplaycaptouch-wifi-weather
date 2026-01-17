//! Touch I2C scan scaffold for Phase 6A.

use esp_hal::{
    gpio::{Output, interconnect::PeripheralOutput},
    i2c::master::{Config as I2cConfig, I2c, Instance},
    time::Rate,
};
use esp_println::println;

pub struct TouchBus<'d> {
    i2c: I2c<'d, esp_hal::Blocking>,
    #[allow(dead_code)]
    rst: Option<Output<'d>>,
}

const CST816_ADDR: u8 = 0x15;
const CST816_CHIP_ID_REG: u8 = 0xA7;
const CST816_DATA_REG: u8 = 0x01;

impl<'d> TouchBus<'d> {
    pub fn new(
        i2c: impl Instance + 'd,
        sda: impl PeripheralOutput<'d>,
        scl: impl PeripheralOutput<'d>,
        rst: Option<Output<'d>>,
    ) -> Self {
        let i2c = I2c::new(
            i2c,
            I2cConfig::default().with_frequency(Rate::from_khz(400)),
        )
        .unwrap()
        .with_sda(sda)
        .with_scl(scl);

        Self { i2c, rst }
    }

    pub fn chip_id(&mut self) -> Option<u8> {
        let mut buf = [0u8];
        self.i2c
            .write_read(CST816_ADDR, &[CST816_CHIP_ID_REG], &mut buf)
            .ok()
            .map(|_| buf[0])
    }

    pub fn poll_touch(&mut self) -> Option<(u16, u16)> {
        let mut data = [0u8; 6];
        if self
            .i2c
            .write_read(CST816_ADDR, &[CST816_DATA_REG], &mut data)
            .is_err()
        {
            return None;
        }

        let points = data[1] & 0x0F;
        if points == 0 {
            return None;
        }

        let x = (u16::from(data[2] & 0x0F) << 8) | u16::from(data[3]);
        let y = (u16::from(data[4] & 0x0F) << 8) | u16::from(data[5]);

        Some((x, y))
    }

    pub fn scan(&mut self) {
        println!("[I2C] scanning bus...");
        for addr in 0x08..0x78 {
            let mut byte = [0u8];
            if self.i2c.read(addr, &mut byte).is_ok() {
                println!("[I2C] found device at 0x{:02X}", addr);
            }
        }
    }
}
