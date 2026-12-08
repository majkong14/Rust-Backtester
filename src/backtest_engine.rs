use crate::run_cfg::RunConfig;

pub struct BacktestEngine<'a> {
    config: &'a RunConfig,
    cash: f64,
    lots: f64,
}

impl<'a> BacktestEngine<'a> {
    pub fn new(config: &'a RunConfig) -> Self {
        Self {
            config,
            cash: config.initial_cash,
            lots: 0.0,
        }
    }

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

#[cfg(test)]
mod tests {
    use super::BacktestEngine;
    use crate::run_cfg::RunConfig;

    fn config(initial_cash: f64, leverage: f64, reversed_logic: bool) -> RunConfig {
        RunConfig {
            initial_cash,
            leverage,
            fast_period: 2,
            slow_period: 3,
            signals_shift: 1,
            exec_prices: 'o',
            reversed_logic,
        }
    }

    fn assert_matches_functional(prices: &[f64], signals: &[bool], config: &RunConfig) {
        let expected = crate::backtest::backtest(
            prices,
            signals,
            config.initial_cash,
            config.leverage,
            config.reversed_logic,
        );
        let mut engine = BacktestEngine::new(config);
        let actual = engine.run(prices, signals);

        match (actual, expected) {
            (Ok((actual_equity, actual_weights)), Ok((expected_equity, expected_weights))) => {
                assert_series_close(&actual_equity, &expected_equity);
                assert_series_close(&actual_weights, &expected_weights);
            }
            (Err(actual_error), Err(expected_error)) => assert_eq!(actual_error, expected_error),
            (actual, expected) => panic!(
                "functional and OOP backtests disagree: OOP={actual:?}, functional={expected:?}"
            ),
        }
    }

    fn assert_series_close(actual: &[f64], expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());

        for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
            let tolerance = 1e-9 + 1e-12 * expected.abs();
            assert!(
                (actual - expected).abs() <= tolerance,
                "value at index {index}: expected {expected}, got {actual}, tolerance {tolerance}"
            );
        }
    }

    #[test]
    fn matches_functional_backtest_with_no_entries() {
        let config = config(1_000.0, 1.0, false);
        assert_matches_functional(&[100.0, 110.0, 120.0], &[false; 3], &config);
    }

    #[test]
    fn matches_functional_backtest_with_leverage() {
        let config = config(1_000.0, 2.0, false);
        assert_matches_functional(
            &[100.0, 110.0, 120.0, 130.0],
            &[false, true, true, false],
            &config,
        );
    }

    #[test]
    fn matches_functional_backtest_with_short_position() {
        let config = config(1_000.0, 1.0, true);
        assert_matches_functional(
            &[100.0, 110.0, 120.0, 130.0],
            &[false, true, true, false],
            &config,
        );
    }

    #[test]
    fn matches_functional_backtest_with_entry_on_final_bar() {
        let config = config(1_000.0, 1.0, false);
        assert_matches_functional(&[100.0, 110.0, 120.0], &[false, false, true], &config);
    }

    #[test]
    fn matches_functional_backtest_on_input_length_error() {
        let config = config(1_000.0, 1.0, false);
        assert_matches_functional(&[100.0, 110.0], &[false], &config);
    }

    #[test]
    fn matches_functional_backtest_on_empty_input_error() {
        let config = config(1_000.0, 1.0, false);
        assert_matches_functional(&[], &[], &config);
    }

    #[test]
    fn matches_functional_backtest_on_invalid_leverage_error() {
        let config = config(1_000.0, 0.0, false);
        assert_matches_functional(&[100.0, 110.0], &[false, true], &config);
    }

    #[test]
    fn matches_functional_backtest_on_invalid_cash_error() {
        let config = config(f64::NAN, 1.0, false);
        assert_matches_functional(&[100.0, 110.0], &[false, true], &config);
    }

    #[test]
    fn matches_functional_backtest_on_invalid_price_error() {
        let config = config(1_000.0, 1.0, false);
        assert_matches_functional(&[100.0, f64::NAN], &[false, true], &config);
    }

    #[test]
    fn matches_functional_backtest_on_zero_equity_error() {
        let config = config(1_000.0, 2.0, false);
        assert_matches_functional(&[100.0, 100.0, 50.0], &[false, true, true], &config);
    }
}
