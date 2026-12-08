use crate::data::Ohlcv;
use crate::indicators::Sma;
use crate::run_cfg::RunConfig;
use crate::signals::SmaCrossover;
use crate::utils::shift_np;
use std::io;

pub fn read_run_config() -> Result<RunConfig, Box<dyn std::error::Error>> {
    let mut input = String::new();
    let mut config = RunConfig::default();

    println!("Enter execution prices - O (Open) or C (Close):");
    io::stdin().read_line(&mut input)?;

    config.exec_prices = input
        .trim()
        .to_ascii_lowercase()
        .chars()
        .next()
        .ok_or("Input cannot be empty")?;

    input.clear();
    println!("Enter initial cash:");
    io::stdin().read_line(&mut input)?;
    config.initial_cash = input.trim().parse::<f64>()?;

    input.clear();
    println!("Enter leverage:");
    io::stdin().read_line(&mut input)?;
    config.leverage = input.trim().parse::<f64>()?;

    input.clear();
    println!("Reverse the logic? (Y/N):");
    io::stdin().read_line(&mut input)?;

    config.reversed_logic = match input.trim().to_ascii_lowercase().as_str() {
        "y" => true,
        "n" => false,
        _ => return Err("Enter Y or N".into()),
    };

    input.clear();
    println!("Enter fast MA period:");
    io::stdin().read_line(&mut input)?;
    config.fast_period = input.trim().parse::<usize>()?;

    input.clear();
    println!("Enter slow MA period:");
    io::stdin().read_line(&mut input)?;
    config.slow_period = input.trim().parse::<usize>()?;

    input.clear();
    println!("Enter signals shift (bars):");
    io::stdin().read_line(&mut input)?;
    config.signals_shift = input.trim().parse::<usize>()?;

    config.validate()?;

    Ok(config)
}

pub fn prepare_backtest(
    data: &Ohlcv,
    config: &RunConfig,
) -> Result<(Vec<f64>, Vec<bool>), Box<dyn std::error::Error>> {
    let execution_prices: Vec<f64> = match config.exec_prices {
        'o' => data.open.to_vec(),
        'c' => data.close.to_vec(),
        _ => return Err("Enter O or C".into()),
    };

    let fast_sma = Sma::new(config.fast_period);
    let slow_sma = Sma::new(config.slow_period);

    let signals = SmaCrossover::new(fast_sma, slow_sma)
        .calculate(&data.close)
        .map_err(std::io::Error::other)?;

    let signals_shift = isize::try_from(config.signals_shift)?;
    let signals_shifted = shift_np(&signals, signals_shift, false);

    Ok((execution_prices, signals_shifted))
}

#[cfg(test)]
mod tests {
    use super::prepare_backtest;
    use crate::backtest_engine::BacktestEngine;
    use crate::data::Ohlcv;
    use crate::run_cfg::RunConfig;
    use chrono::NaiveDate;

    fn data_fixture() -> Ohlcv {
        Ohlcv {
            timestamp: (1..=7)
                .map(|day| NaiveDate::from_ymd_opt(2024, 1, day).unwrap())
                .collect(),
            open: vec![10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0],
            high: vec![11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0],
            low: vec![0.5, 1.5, 2.5, 1.5, 0.5, 1.5, 2.5],
            close: vec![1.0, 2.0, 3.0, 2.0, 1.0, 2.0, 3.0],
            volume: vec![100.0; 7],
        }
    }

    fn assert_matches_functional(
        actual_equity: &[f64],
        actual_weights: &[f64],
        actual_prices: &[f64],
        actual_signals: &[bool],
        data: &Ohlcv,
        config: &RunConfig,
    ) {
        let expected_prices = match config.exec_prices {
            'o' => &data.open,
            'c' => &data.close,
            _ => panic!("test config has an invalid execution price"),
        };
        let raw_signals = crate::sma_crossover::sma_crossover(
            &data.close,
            config.fast_period,
            config.slow_period,
        )
        .expect("functional crossover should succeed");
        let shift = isize::try_from(config.signals_shift).expect("test shift should fit in isize");
        let expected_signals = crate::utils::shift_np(&raw_signals, shift, false);

        assert_eq!(actual_prices, expected_prices);
        assert_eq!(actual_signals, expected_signals);

        let (expected_equity, expected_weights) = crate::backtest::backtest(
            expected_prices,
            &expected_signals,
            config.initial_cash,
            config.leverage,
            config.reversed_logic,
        )
        .expect("functional backtest should succeed");

        assert_series_close(actual_equity, &expected_equity);
        assert_series_close(actual_weights, &expected_weights);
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
    fn run_backtest_shifts_close_signals_and_executes_at_open() {
        let data = data_fixture();
        let config = RunConfig {
            initial_cash: 1_000.0,
            leverage: 1.0,
            fast_period: 2,
            slow_period: 3,
            signals_shift: 1,
            exec_prices: 'o',
            reversed_logic: false,
        };

        let (prices, signals) =
            prepare_backtest(&data, &config).expect("backtest inputs should be prepared");
        let mut backtest_engine = BacktestEngine::new(&config);
        let (equity, weights) = backtest_engine
            .run(&prices, &signals)
            .expect("backtest should succeed");

        assert_matches_functional(&equity, &weights, &prices, &signals, &data, &config);

        assert_eq!(
            equity,
            [
                1_000.0, 1_000.0, 1_000.0, 1_000.0, 1_076.0, 1_152.0, 1_152.0,
            ]
        );
        let expected_weights = [0.0, 0.0, 0.0, 988.0 / 1_000.0, 1_064.0 / 1_076.0, 0.0, 0.0];
        let tolerance = 1e-5;
        assert_eq!(weights.len(), expected_weights.len());
        for (index, (actual, expected)) in weights.iter().zip(expected_weights).enumerate() {
            assert!(
                (actual - expected).abs() < tolerance,
                "weight at index {index}: expected {expected}, got {actual}"
            );
        }
    }

    #[test]
    fn run_backtest_shifts_close_signals_and_executes_at_close() {
        let data = data_fixture();
        let config = RunConfig {
            initial_cash: 1_000.0,
            leverage: 1.0,
            fast_period: 2,
            slow_period: 3,
            signals_shift: 1,
            exec_prices: 'c',
            reversed_logic: false,
        };

        let (prices, signals) =
            prepare_backtest(&data, &config).expect("backtest inputs should be prepared");
        let mut backtest_engine = BacktestEngine::new(&config);
        let (equity, weights) = backtest_engine
            .run(&prices, &signals)
            .expect("backtest should succeed");

        assert_matches_functional(&equity, &weights, &prices, &signals, &data, &config);

        assert_eq!(
            equity,
            [1_000.0, 1_000.0, 1_000.0, 1_000.0, 500.0, 1_000.0, 1_000.0]
        );
        assert_eq!(weights, [0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
    }
}
