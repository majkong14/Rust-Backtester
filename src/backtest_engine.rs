use crate::run_cfg::RunConfig;

pub struct BacktestEngine<'a> {
    pub config: &'a RunConfig,
    pub cash: f64,
    pub lots: f64,
}

impl<'a> BacktestEngine<'a> {
    fn validate(&self, prices: &[f64], signals: &[bool]) -> Result<(), &'static str> {
        if prices.len() != signals.len() {
            return Err("Input lengths must match");
        }
        if prices.is_empty() || signals.is_empty() {
            return Err("Input must not be empty");
        }
        if !self.config.leverage.is_finite() || self.config.leverage <= 0.0 {
            return Err("Leverage must be finite and positive");
        }
        if self.config.initial_cash.is_nan()
            || !self.config.initial_cash.is_finite()
            || self.config.initial_cash <= 0.0
        {
            return Err("Initial cash must be finite and positive");
        }
        if prices.iter().any(|p| !p.is_finite() || *p <= 0.0) {
            return Err("Prices must be finite and positive");
        }

        Ok(())
    }

    pub fn new(config: &'a RunConfig) -> Self {
        Self {
            config,
            cash: config.initial_cash,
            lots: 0.0,
        }
    }

    pub fn run(
        &mut self,
        prices: &[f64],
        signals: &[bool],
    ) -> Result<(Vec<f64>, Vec<f64>), &'static str> {
        self.validate(prices, signals)?;

        // declarations
        self.lots = 0.0;
        self.cash = self.config.initial_cash;
        let mut equity = vec![self.config.initial_cash; signals.len()];
        let mut weights = vec![0.0; signals.len()];

        let trading_dir = (-1.0_f64).powi(self.config.reversed_logic as i32);

        // main loop
        for t in 1..(signals.len()) {
            let (curr_price, curr_signal) = (prices[t], signals[t]);

            if self.lots == 0.0 {
                if curr_signal {
                    self.lots = (self.config.leverage * self.cash / curr_price).floor();
                    self.cash -= trading_dir * self.lots * curr_price;
                }
            } else {
                if !curr_signal {
                    self.cash += trading_dir * self.lots * curr_price;
                    self.lots = 0.0;
                }
            }

            equity[t] = self.cash + trading_dir * self.lots * curr_price;
            if !equity[t].is_finite() || equity[t] <= 0.0 {
                return Err("Equity must be finite and positive");
            }
            weights[t] = trading_dir * self.lots * curr_price / equity[t];
        }

        Ok((equity, weights))
    }
}
