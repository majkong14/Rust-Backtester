pub fn backtest(
    prices: &[f64],
    signals: &[bool],
    initial_cash: f64,
    leverage: f64,
    reversed_logic: bool,
) -> Result<(Vec<f64>, Vec<f64>), &'static str> {
    //checks
    {
        if prices.len() != signals.len() {
            return Err("Input lengths must match");
        }
        if prices.is_empty() || signals.is_empty() {
            return Err("Input must not be empty");
        }
        if leverage.is_nan() || !leverage.is_finite() || leverage <= 0.0 {
            return Err("Leverage must be finite and positive");
        }
        if initial_cash.is_nan() || !initial_cash.is_finite() || initial_cash <= 0.0 {
            return Err("Initial cash must be finite and positive");
        }
        if prices.iter().any(|p| !p.is_finite() || *p <= 0.0) {
            return Err("Prices must be finite and positive");
        }
    }

    // declarations
    let mut lots = 0.0;
    let mut position = 0.0;
    let mut cash = initial_cash;
    let mut equity = vec![initial_cash; signals.len()];
    let mut weights = vec![0.0; signals.len()];

    let trading_dir = (-1.0_f64).powi(reversed_logic as i32);

    // main loop
    for t in 1..(signals.len()) {
        let (curr_price, curr_signal) = (prices[t], signals[t]);

        if lots == 0.0 {
            if curr_signal {
                lots = (leverage * cash / curr_price).floor();
                position = trading_dir * lots;
                cash -= position * curr_price;
            }
        } else {
            if !curr_signal {
                cash += position * curr_price;
                position = 0.0;
                lots = 0.0;
            }
        }

        equity[t] = cash + position * curr_price;
        if !equity[t].is_finite() || equity[t] <= 0.0 {
            return Err("Equity must be finite and positive");
        }
        weights[t] = position * curr_price / equity[t];
    }

    Ok((equity, weights))
}

#[cfg(test)]
mod tests {
    use super::backtest;

    //constants
    const TOL: f64 = 1e-5;

    //helper
    fn cmp_with_tol(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() < eps
    }

    //test template functions
    fn test_backtest_equity(
        expected_eq: &[f64],
        expected_weights: &[f64],
        prices: &[f64],
        signals: &[bool],
        initial_cash: f64,
        leverage: f64,
        reversed_logic: bool,
    ) {
        let actual = backtest(prices, signals, initial_cash, leverage, reversed_logic);

        let (actual_eq, actual_weights) = match actual {
            Ok(values) => values,
            Err(error) => panic!("backtest returned an error: {error}"),
        };

        assert_eq!(actual_eq.len(), expected_eq.len());
        assert_eq!(actual_weights.len(), expected_weights.len());

        assert!(
            actual_eq
                .iter()
                .zip(expected_eq.iter())
                .all(|(a, b)| cmp_with_tol(*a, *b, TOL))
        );
        assert!(
            actual_weights
                .iter()
                .zip(expected_weights.iter())
                .all(|(a, b)| cmp_with_tol(*a, *b, TOL))
        );
    }

    fn test_backtest_err(
        expected_err: &str,
        prices: &[f64],
        signals: &[bool],
        initial_cash: f64,
        leverage: f64,
        reversed_logic: bool,
    ) {
        let actual_eq = backtest(prices, signals, initial_cash, leverage, reversed_logic);

        match actual_eq {
            Ok(_) => panic!("expected an error: {expected_err}"),
            Err(error) => assert_eq!(error, expected_err),
        }
    }

    //tests
    #[test]
    fn test_long_uses_whole_lots_and_keeps_cash_remainder() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = false;

        // The signals are already aligned with execution prices.
        // At 110, the account buys 9 shares and keeps 10 in cash.
        let expected_eq = &[1000.0, 1000.0, 1090.0, 1180.0];
        let expected_weights = &[0.0, 0.99, 1080.0 / 1090.0, 0.0];
        let prices = &[100.0, 110.0, 120.0, 130.0];
        let signals = &[false, true, true, false];

        test_backtest_equity(
            expected_eq,
            expected_weights,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_no_entries() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = false;

        let expected_eq = &[1000.0; 4];
        let expected_weights = &[0.0; 4];
        let prices = &[100.0, 110.0, 120.0, 130.0];
        let signals = &[false; 4];

        test_backtest_equity(
            expected_eq,
            expected_weights,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_entry_at_final_execution_price_has_no_instant_pnl() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = false;

        let expected_eq = &[1000.0; 4];
        let expected_weights = &[0.0, 0.0, 0.0, 0.91];
        let prices = &[100.0, 110.0, 120.0, 130.0];
        // The aligned signal opens at the final price; there is no later bar.
        let signals = &[false, false, false, true];

        test_backtest_equity(
            expected_eq,
            expected_weights,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_leverage() {
        let leverage: f64 = 2.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = false;

        // 18 shares at 110; the remaining cash is -980 (borrowed amount).
        let expected_eq = &[1000.0, 1000.0, 1180.0, 1360.0];
        let expected_weights = &[0.0, 1.98, 2160.0 / 1180.0, 0.0];
        let prices = &[100.0, 110.0, 120.0, 130.0];
        let signals = &[false, true, true, false];

        test_backtest_equity(
            expected_eq,
            expected_weights,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_reversed_logic() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        // Short 9 shares at 110; proceeds stay in cash until the cover.
        let expected_eq = &[1000.0, 1000.0, 910.0, 820.0];
        let expected_weights = &[0.0, -0.99, -1080.0 / 910.0, 0.0];
        let prices = &[100.0, 110.0, 120.0, 130.0];
        let signals = &[false, true, true, false];

        test_backtest_equity(
            expected_eq,
            expected_weights,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_input_len_mismatch() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        let prices = &[110.0, 120.0, 130.0];
        let signals = &[true, true, false, false];
        let expected_err = "Input lengths must match";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_empty_inputs() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        let prices = &[];
        let signals = &[];
        let expected_err = "Input must not be empty";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_negative_leverage() {
        let leverage: f64 = -1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        let prices = &[100.0, 110.0, 120.0, 130.0];
        let signals = &[true, true, false, false];
        let expected_err = "Leverage must be finite and positive";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_negative_initial_cash() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = -1000.0;
        let reversed_logic: bool = true;

        let prices = &[100.0, 110.0, 120.0, 130.0];
        let signals = &[true, true, false, false];
        let expected_err = "Initial cash must be finite and positive";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_nan_prices() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        let prices = &[100.0, f64::NAN, 120.0, 130.0];
        let signals = &[true, true, false, false];
        let expected_err = "Prices must be finite and positive";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_inf_prices() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        let prices = &[100.0, f64::INFINITY, 120.0, 130.0];
        let signals = &[true, true, false, false];
        let expected_err = "Prices must be finite and positive";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_zero_prices() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        let prices = &[100.0, 100.0, 120.0, 0.0];
        let signals = &[true, true, false, false];
        let expected_err = "Prices must be finite and positive";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_neg_prices() {
        let leverage: f64 = 1.0;
        let initial_cash: f64 = 1000.0;
        let reversed_logic: bool = true;

        let prices = &[100.0, 100.0, 120.0, -130.0];
        let signals = &[true, true, false, false];
        let expected_err = "Prices must be finite and positive";

        test_backtest_err(
            expected_err,
            prices,
            signals,
            initial_cash,
            leverage,
            reversed_logic,
        )
    }

    #[test]
    fn test_equity_zero_returns_error() {
        let prices = &[100.0, 100.0, 50.0];
        let signals = &[false, true, true];
        let expected_err = "Equity must be finite and positive";

        test_backtest_err(expected_err, prices, signals, 1_000.0, 2.0, false)
    }
}
