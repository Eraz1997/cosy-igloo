use crate::error::Error;
use esp_hal::{
    gpio::DriveMode,
    ledc::{
        Ledc, LowSpeed,
        channel::{
            Channel, ChannelHW, ChannelIFace, Number as ChannelNumber,
            config::Config as ChannelConfig,
        },
        timer::{
            LSClockSource, Number as TimerNumber, Timer, TimerIFace,
            config::{Config as TimerConfig, Duty},
        },
    },
    peripherals::GPIO3,
    time::Rate,
};

pub struct ServoManager<'a> {
    channel: Channel<'a, LowSpeed>,
    min_pulse: u32,
    pulse_delta: u32,
}

impl<'a> ServoManager<'a> {
    pub fn new(
        servo_pin: GPIO3<'a>,
        ledc: &Ledc<'a>,
        timer: &'a Timer<'a, LowSpeed>,
        min_pulse: u32,
        pulse_delta: u32,
    ) -> Result<Self, Error> {
        let mut channel = ledc.channel(ChannelNumber::Channel0, servo_pin);
        channel.configure(ChannelConfig {
            timer,
            duty_pct: 5, // safe value for any servo
            drive_mode: DriveMode::PushPull,
        })?;

        log::info!("servo initialised");

        Ok(Self {
            channel,
            min_pulse,
            pulse_delta,
        })
    }

    pub fn create_timer<'b>(ledc: &Ledc<'b>, frequency: u32) -> Result<Timer<'b, LowSpeed>, Error> {
        let mut timer = ledc.timer::<LowSpeed>(TimerNumber::Timer0);
        timer.configure(TimerConfig {
            duty: Duty::Duty14Bit,
            clock_source: LSClockSource::APBClk,
            frequency: Rate::from_hz(frequency),
        })?;

        Ok(timer)
    }

    pub fn set_servo_position(&self, percentage: u32) {
        let duty = self.min_pulse + self.pulse_delta * percentage / 100;
        self.channel.set_duty_hw(duty);
    }
}
