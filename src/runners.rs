use crate::backtest::backtest;
use crate::data::Ohlcv;
use crate::run_cfg::RunConfig;
use crate::signals::sma_crossover;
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

pub fn run_backtest(
    data: &Ohlcv,
    config: &RunConfig,
) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
    let execution_prices: &[f64] = match config.exec_prices {
        'o' => &data.open,
        'c' => &data.close,
        _ => return Err("Enter O or C".into()),
    };

    let signals = sma_crossover(&data.close, config.fast_period, config.slow_period)
        .map_err(std::io::Error::other)?;

    let signals_shift = isize::try_from(config.signals_shift)?;
    let signals_shifted = shift_np(&signals, signals_shift, false);

    let equity = backtest(
        execution_prices,
        &signals_shifted,
        config.initial_cash,
        config.leverage,
        config.reversed_logic,
    )
    .map_err(std::io::Error::other)?;

    Ok(equity)
}
