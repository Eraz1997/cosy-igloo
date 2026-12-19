use core::str::FromStr;

use crate::error::Error;

pub enum LogInterface {
    Uart,
    Usb,
}

impl FromStr for LogInterface {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "uart" => Ok(Self::Uart),
            "usb" => Ok(Self::Usb),
            _ => Err(Error::ParseLogInterface),
        }
    }
}
