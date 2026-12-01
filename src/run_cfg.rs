use std::io;

#[derive(Default)]
pub struct RunConfig {
    pub initial_cash: f64,
    pub leverage: f64,
    pub fast_period: usize,
    pub slow_period: usize,
    pub signals_shift: usize,
    pub exec_prices: char,
    pub reversed_logic: bool,
}

impl RunConfig {
    pub fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        if self.initial_cash <= 0.0 {
            return Err(io::Error::other("initial cash must be positive").into());
        }

        if !self.initial_cash.is_finite() {
            return Err(io::Error::other("initial cash must be finite and not NaN").into());
        }

        if self.leverage <= 0.0 {
            return Err(io::Error::other("leverage must be positive").into());
        }

        if !self.leverage.is_finite() {
            return Err(io::Error::other("leverage must be finite and not NaN").into());
        }

        if self.fast_period == 0 {
            return Err(io::Error::other("fast SMA period must be positive").into());
        }

        if self.slow_period == 0 {
            return Err(io::Error::other("slow SMA period must be positive").into());
        }

        if self.signals_shift < 1 {
            return Err(io::Error::other("signals shift value must be in [1, inf]").into());
        }

        if !matches!(self.exec_prices, 'o' | 'c') {
            return Err(io::Error::other("exec_prices must be 'o' or 'c'").into());
        }

        Ok(())
    }
}
