//! Module for MCXA1xx family

use crate::_generated::Peripherals;

/// Initialize HAL with configuration (mirrors embassy-imxrt style). Minimal: just take peripherals.
/// Also applies configurable NVIC priority for the OSTIMER OS_EVENT interrupt (no enabling).
pub fn init(cfg: crate::config::Config) -> Peripherals {
    // Might not need to be mutable if none of the `...-as-gpio` features are active.
    #[allow(unused_mut)]
    let mut peripherals = Peripherals::take();

    // Configure clocks
    crate::clocks::init(cfg.clock_cfg).unwrap();

    // Initialize the selected embassy-time global driver.
    // NOTE: As early as possible, but MUST be AFTER clocks!
    crate::init_time_driver(cfg.time_interrupt_priority);

    // Enable interrupts
    unsafe {
        cortex_m::interrupt::enable();
    }

    peripherals
}

pub(crate) mod clock_limits {
    use crate::chips::ClockLimits;

    pub const VDD_CORE_MID_DRIVE_WAIT_STATE_LIMITS: &[(u32, u8)] = &[(24_000_000, 0b0000)];
    // <= 48MHz
    pub const VDD_CORE_MID_DRIVE_MAX_WAIT_STATES: u8 = 0b0001;    
    
    pub const VDD_CORE_NORMAL_DRIVE_WAIT_STATE_LIMITS: &[(u32, u8)] =
        &[(32_000_000, 0b0000), (64_000_000, 0b0001)];
    // <= 96MHz
    pub const VDD_CORE_NORMAL_DRIVE_MAX_WAIT_STATES: u8 = 0b0010;

    impl ClockLimits {
        pub const MID_DRIVE: Self = Self {
            fro_hf: 96_000_000,
            fro_hf_div: 48_000_000,
            main_clk: 96_000_000,
            cpu_clk: 48_000_000,
            // clk_16k: 16_384,
            // clk_in: 50_000_000,
            // clk_48m: 48_000_000,
            // fro_12m: 12_000_000,
            // fro_12m_div: 12_000_000,
            // clk_1m: 1_000_000,
            // system_clk: 48_000_000,
            // bus_clk: 48_000_000,
            // slow_clk: 12_000_000,
        };

        pub const NORMAL_DRIVE: Self = Self {
            fro_hf: 192_000_000,
            fro_hf_div: 96_000_000,
            main_clk: 192_000_000,
            cpu_clk: 96_000_000,
            // clk_16k: 16_384,
            // clk_in: 50_000_000,
            // clk_48m: 48_000_000,
            // fro_12m: 12_000_000,
            // fro_12m_div: 12_000_000,
            // clk_1m: 1_000_000,
            // system_clk: 96_000_000,
            // bus_clk: 96_000_000,
            // slow_clk: 24_000_000,
        };    
    }
}
