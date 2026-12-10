#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use embassy_executor::Spawner;
use embassy_mcxa as hal;
use hal::clocks::PoweredClock;
use hal::clocks::config::{SoscConfig, SoscMode, MainClockSource};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let mut config = hal::config::Config::default();
    config.clock_cfg.sosc = Some(SoscConfig {
        mode: SoscMode::CrystalOscillator,
        frequency: 16_000_000,
        power: PoweredClock::NormalEnabledDeepSleepDisabled,
    });
    config.clock_cfg.main_clock.source = MainClockSource::SoscClkIn;
    let _ = hal::init(config);

    defmt::info!("Hello World!");
}
