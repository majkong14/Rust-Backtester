mod backtest;
mod data;
mod indicators;
mod signals;

use backtest::backtest;
use data::read_ohlcv;
use signals::sma_crossover;
use std::io;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv()?;

    let data_dir = std::env::var("OHLCV_PATH")?;
    let ticker = std::env::var("TICKER")?;
    let filepath = std::path::Path::new(&data_dir).join(format!("{ticker}.csv"));
    let ts_data = read_ohlcv(&filepath)?;
    println!("Loaded {} OHLCV rows for {ticker}", ts_data.timestamp.len());

    let mut input = String::new();

    println!("Enter initial cash:");
    io::stdin().read_line(&mut input)?;
    let initial_cash = input.trim().parse::<f64>()?;

    input.clear();
    println!("Enter leverage:");
    io::stdin().read_line(&mut input)?;
    let leverage = input.trim().parse::<f64>()?;

    input.clear();
    println!("Reverse the logic? (Y/N):");
    io::stdin().read_line(&mut input)?;

    let reversed_logic = match input.trim().to_ascii_lowercase().as_str() {
        "y" => true,
        "n" => false,
        _ => return Err("Enter Y or N".into()),
    };

    input.clear();
    println!("Enter fast MA period:");
    io::stdin().read_line(&mut input)?;
    let fast_period = input.trim().parse::<usize>()?;

    input.clear();
    println!("Enter slow MA period:");
    io::stdin().read_line(&mut input)?;
    let slow_period = input.trim().parse::<usize>()?;

    let signals =
        sma_crossover(&ts_data.open, fast_period, slow_period).map_err(std::io::Error::other)?;
    println!("Signals: {signals:?}");

    let equity = backtest(
        &ts_data.open,
        &signals,
        initial_cash,
        leverage,
        reversed_logic,
    )
    .map_err(std::io::Error::other)?;
    println!("Equity: {equity:?}");

    Ok(())
}
