use crate::{error::Error, models::LogInterface};

pub struct Settings {
    pub servo_ledc_rate: u32,
    pub servo_ledc_min_pulse: u32,
    pub servo_ledc_pulse_delta: u32,
    pub log_interface: LogInterface,
}

impl Settings {
    pub fn load() -> Result<Self, Error> {
        let servo_ledc_rate = option_env!("SERVO_LEDC_RATE").unwrap_or("50").parse()?;
        let servo_ledc_min_pulse = option_env!("SERVO_LEDC_MIN_PULSE")
            .unwrap_or("696")
            .parse()?;
        let servo_ledc_pulse_delta = option_env!("SERVO_LEDC_PULSE_DELTA")
            .unwrap_or("1024")
            .parse()?;
        let log_interface = option_env!("LOG_INTERFACE").unwrap_or("usb").parse()?;

        Ok(Self {
            servo_ledc_rate,
            servo_ledc_min_pulse,
            servo_ledc_pulse_delta,
            log_interface,
        })
    }
}
