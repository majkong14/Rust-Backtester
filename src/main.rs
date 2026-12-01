mod backtest;
mod data;
mod indicators;
mod run_cfg;
mod signals;
mod utils;

use backtest::backtest;
use data::{Ohlcv, read_ohlcv, save_csv};
use run_cfg::RunConfig;
use signals::sma_crossover;
use std::io;
use utils::shift_np;

fn read_run_config() -> Result<RunConfig, Box<dyn std::error::Error>> {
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

fn run_backtest(data: &Ohlcv, config: &RunConfig) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv()?;

    let ticker = std::env::var("TICKER")?;
    let read_dir = std::env::var("READ_DIR")?;
    let save_dir = std::env::var("SAVE_DIR")?;
    let read_filepath = std::path::Path::new(&read_dir).join(format!("{ticker}.csv"));
    let save_filepath = std::path::Path::new(&save_dir).join(format!("{ticker}_result.csv"));
    let cfg_save_filepath = std::path::Path::new(&save_dir).join(format!("{ticker}_config.csv"));

    let config = read_run_config()?;

    let ts_data = read_ohlcv(&read_filepath)?;
    println!("Loaded {} OHLCV rows for {ticker}", ts_data.timestamp.len());

    let equity = run_backtest(&ts_data, &config)?;

    save_csv(
        &ts_data.timestamp,
        &equity,
        &save_filepath,
        &["Date", "Equity"],
    )?;
    println!("Run equity saved to {:?}", save_filepath.to_str());

    config.to_csv(&cfg_save_filepath)?;
    println!("Run config saved to {:?}", cfg_save_filepath.to_str());

    Ok(())
}
