//! Polling serial console for `i`/`p`/`r` commands (Phase 3).
//! Uses USB Serial/JTAG in blocking mode.

use esp_hal::{Blocking, peripherals::USB_DEVICE, usb_serial_jtag::UsbSerialJtag};
use esp_println::println;
use nb::Error::WouldBlock;

pub enum Command {
    Reboot,
}

pub struct Console<'d> {
    usb: UsbSerialJtag<'d, Blocking>,
}

impl<'d> Console<'d> {
    pub fn new(usb: USB_DEVICE<'d>) -> Self {
        let usb = UsbSerialJtag::new(usb);
        Self { usb }
    }

    /// Poll and handle commands. Returns Some(Command) when action requested.
    pub fn poll(&mut self) -> Option<Command> {
        match self.usb.read_byte() {
            Ok(b'i') => {
                println!("[CMD] i -> info");
                println!(
                    "chip=esp32c6 display=st7789v2 touch=cst816(polling) imu=qmi8658 sd=spi-shared"
                );
            }
            Ok(b'p') => {
                println!("[CMD] p -> pins");
                println!(
                    "LCD MOSI=4 CLK=5 DC=6 CS=7 RST=14 BL=15 | SD MOSI=4 CLK=5 MISO=19 CS=20 | Touch/IMU SCL=8 SDA=18 | IMU_INT1=1 IMU_INT2=2"
                );
            }
            Ok(b'r') => {
                println!("[CMD] r -> reboot");
                return Some(Command::Reboot);
            }
            Ok(_) | Err(WouldBlock) => {}
            Err(err) => {
                println!("[CMD] err: {:?}", err);
            }
        }

        None
    }
}
