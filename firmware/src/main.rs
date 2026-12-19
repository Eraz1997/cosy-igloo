#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;

use crate::{
    error::Error,
    managers::{peripherals::PeripheralsManager, servo::ServoManager},
    settings::Settings,
    state::State,
};

mod error;
mod managers;
mod models;
mod settings;
mod state;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
async fn main(_spawner: Spawner) {
    if let Err(error) = run_application().await {
        error.log();
    }
}

async fn run_application() -> Result<(), Error> {
    let settings = Settings::load()?;

    let peripherals_manager = PeripheralsManager::new(&settings.log_interface);

    let servo_timer =
        ServoManager::create_timer(&peripherals_manager.ledc, settings.servo_ledc_rate)?;
    let servo_manager = ServoManager::new(
        peripherals_manager.servo_pin,
        &peripherals_manager.ledc,
        &servo_timer,
        settings.servo_ledc_min_pulse,
        settings.servo_ledc_pulse_delta,
    )?;

    let state = State { servo_manager };

    log::info!("application setup completed");

    let mut position = 0;

    loop {
        log::info!("position update: {}", position);
        state.servo_manager.set_servo_position(position);
        position = (position + 5) % 101;
        Timer::after(Duration::from_millis(500)).await;
    }
}
