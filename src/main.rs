#[cfg(test)]
mod backtest;
#[cfg(test)]
mod sma;
#[cfg(test)]
mod sma_crossover;

mod backtest_engine;
mod data;
mod indicators;
mod run_cfg;
mod runners;
mod signals;
mod utils;

use backtest_engine::BacktestEngine;
use data::{read_ohlcv, save_csv};
use runners::{prepare_backtest, read_run_config};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv()?;

    let ticker = std::env::var("TICKER")?;
    let read_dir = std::env::var("READ_DIR")?;
    let save_dir = std::env::var("SAVE_DIR")?;
    let read_filepath = std::path::Path::new(&read_dir).join(format!("{ticker}.csv"));
    let eqt_save_filepath = std::path::Path::new(&save_dir).join(format!("{ticker}_equity.csv"));
    let wts_save_filepath = std::path::Path::new(&save_dir).join(format!("{ticker}_weights.csv"));
    let cfg_save_filepath = std::path::Path::new(&save_dir).join(format!("{ticker}_config.csv"));

    let config = read_run_config()?;

    let ts_data = read_ohlcv(&read_filepath)?;
    println!("Loaded {} OHLCV rows for {ticker}", ts_data.timestamp.len());

    let (prices, signals) = prepare_backtest(&ts_data, &config)?;

    let mut backtest_engine = BacktestEngine::new(&config);
    let (equity, weights) = backtest_engine.run(&prices, &signals)?;

    save_csv(
        &ts_data.timestamp,
        &equity,
        &eqt_save_filepath,
        &["Date", "Equity"],
    )?;
    println!("Run equity saved to {:?}", eqt_save_filepath.to_str());

    save_csv(
        &ts_data.timestamp,
        &weights,
        &wts_save_filepath,
        &["Date", "Weights"],
    )?;
    println!("Run weights saved to {:?}", wts_save_filepath.to_str());

    config.to_csv(&cfg_save_filepath)?;
    println!("Run config saved to {:?}", cfg_save_filepath.to_str());

    Ok(())
}
