//! Minimal ST7789V2 bring-up for solid fill and embedded-graphics (Phase 4/5).

use esp_hal::{
    Blocking,
    gpio::{Level, Output, OutputConfig},
    spi::Mode,
    spi::master::{Config as SpiConfig, Spi},
    time::{Duration, Instant, Rate},
};

use embedded_graphics::{pixelcolor::Rgb565, prelude::*};

pub struct Display<'d> {
    spi: Spi<'d, Blocking>,
    dc: Output<'d>,
    rst: Output<'d>,
    width: u16,
    height: u16,
    x_offset: u16,
    y_offset: u16,
}

impl<'d> Display<'d> {
    pub fn new(
        spi: impl esp_hal::spi::master::Instance + 'd,
        sck: impl esp_hal::gpio::OutputPin + 'd,
        mosi: impl esp_hal::gpio::OutputPin + 'd,
        cs: impl esp_hal::gpio::OutputPin + 'd,
        dc: impl esp_hal::gpio::OutputPin + 'd,
        rst: impl esp_hal::gpio::OutputPin + 'd,
    ) -> Self {
        let spi = Spi::new(
            spi,
            SpiConfig::default()
                .with_frequency(Rate::from_mhz(20))
                .with_mode(Mode::_3),
        )
        .expect("spi init")
        .with_sck(sck)
        .with_mosi(mosi)
        .with_cs(cs);

        let dc = Output::new(dc, Level::Low, OutputConfig::default());
        let rst = Output::new(rst, Level::High, OutputConfig::default());

        Self {
            spi,
            dc,
            rst,
            width: 320,
            height: 170,
            x_offset: 0,
            y_offset: 35, // panel offset for 170px height in landscape
        }
    }

    pub fn init(&mut self) {
        self.reset();

        // Basic ST7789 init (16bpp, inversion on).
        self.command(0x01, &[]); // SWRESET
        delay_ms(120);

        self.command(0x11, &[]); // SLPOUT
        delay_ms(120);

        self.command(0x3A, &[0x55]); // COLMOD: 16bit/pixel
        // MADCTL: RGB, rotate 90° CW for landscape (swap X/Y, mirror X)
        self.command(0x36, &[0x60]);
        self.command(0x21, &[]); // INVON
        self.command(0x29, &[]); // DISPON
        delay_ms(20);
    }

    pub fn fill_rgb565(&mut self, color: u16) {
        self.set_window(0, self.width - 1, 0, self.height - 1);
        self.write_cmd(0x2C); // RAMWR

        let hi = (color >> 8) as u8;
        let lo = color as u8;
        let mut buf = [0u8; 128];
        for chunk in buf.chunks_mut(2) {
            chunk[0] = hi;
            chunk[1] = lo;
        }

        let pixels = u32::from(self.width) * u32::from(self.height);
        let mut remaining = pixels;
        while remaining > 0 {
            let run = remaining.min((buf.len() / 2) as u32);
            self.write_data(&buf[..(run as usize * 2)]);
            remaining -= run;
        }
    }

    fn reset(&mut self) {
        self.rst.set_low();
        delay_ms(20);
        self.rst.set_high();
        delay_ms(120);
    }

    fn set_window(&mut self, x0: u16, x1: u16, y0: u16, y1: u16) {
        let x0 = x0 + self.x_offset;
        let x1 = x1 + self.x_offset;
        let y0 = y0 + self.y_offset;
        let y1 = y1 + self.y_offset;

        self.command(0x2A, &[hi(x0), lo(x0), hi(x1), lo(x1)]); // CASET
        self.command(0x2B, &[hi(y0), lo(y0), hi(y1), lo(y1)]); // RASET
    }

    fn command(&mut self, cmd: u8, data: &[u8]) {
        self.write_cmd(cmd);
        if !data.is_empty() {
            self.write_data(data);
        }
    }

    fn write_cmd(&mut self, cmd: u8) {
        self.dc.set_low();
        let _ = self.spi.write(&[cmd]);
    }

    fn write_data(&mut self, data: &[u8]) {
        self.dc.set_high();
        let _ = self.spi.write(data);
    }
}

impl embedded_graphics::draw_target::DrawTarget for Display<'_> {
    type Color = Rgb565;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = embedded_graphics::Pixel<Self::Color>>,
    {
        for Pixel(Point { x, y }, color) in pixels {
            if x < 0 || y < 0 {
                continue;
            }
            let (x, y) = (x as u16, y as u16);
            if x >= self.width || y >= self.height {
                continue;
            }
            self.set_window(x, x, y, y);
            self.write_cmd(0x2C);
            let rgb = color.into_storage();
            let data = [(rgb >> 8) as u8, rgb as u8];
            self.write_data(&data);
        }
        Ok(())
    }
}

impl OriginDimensions for Display<'_> {
    fn size(&self) -> Size {
        Size::new(self.width.into(), self.height.into())
    }
}

fn hi(v: u16) -> u8 {
    (v >> 8) as u8
}

fn lo(v: u16) -> u8 {
    v as u8
}

fn delay_ms(ms: u32) {
    let start = Instant::now();
    let target = Duration::from_millis(ms as u64);
    while start.elapsed() < target {}
}
