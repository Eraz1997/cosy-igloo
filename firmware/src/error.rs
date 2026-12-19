use core::num::ParseIntError;

use esp_hal::ledc::{channel::Error as ChannelError, timer::Error as TimerError};

#[derive(Debug, Clone)]
pub enum Error {
    Timer(TimerError),
    Channel(ChannelError),
    ParseInt(ParseIntError),
    ParseLogInterface,
}

impl Error {
    pub fn log(self) {
        match self {
            Error::Timer(error) => log::error!("timer error: {:?}", error),
            Error::Channel(error) => log::error!("channel error: {:?}", error),
            Error::ParseInt(error) => log::error!("parsing error: {:?}", error),
            Error::ParseLogInterface => log::error!("parsing error for log interface"),
        }
    }
}

impl From<TimerError> for Error {
    fn from(error: TimerError) -> Self {
        Self::Timer(error)
    }
}

impl From<ChannelError> for Error {
    fn from(error: ChannelError) -> Self {
        Self::Channel(error)
    }
}

impl From<ParseIntError> for Error {
    fn from(error: ParseIntError) -> Self {
        Self::ParseInt(error)
    }
}
