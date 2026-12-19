use esp_hal::{
    ledc::{LSGlobalClkSource, Ledc},
    peripherals::GPIO3,
    timer::timg::TimerGroup,
};

use crate::models::LogInterface;

pub struct PeripheralsManager<'a> {
    pub servo_pin: GPIO3<'a>,
    pub ledc: Ledc<'a>,
}

impl PeripheralsManager<'_> {
    pub fn new(log_interface: &LogInterface) -> Self {
        let peripherals = esp_hal::init(esp_hal::Config::default());

        match log_interface {
            LogInterface::Uart => esp_log::init_uart!(peripherals),
            LogInterface::Usb => esp_log::init_usb!(peripherals),
        }

        let timer_group = TimerGroup::new(peripherals.TIMG0);
        esp_rtos::start(timer_group.timer0);

        let mut ledc = Ledc::new(peripherals.LEDC);
        ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

        log::info!("peripherals initialised");

        Self {
            servo_pin: peripherals.GPIO3,
            ledc,
        }
    }
}
