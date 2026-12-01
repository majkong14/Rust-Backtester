mod backtest;
mod data;
mod indicators;
mod signals;
mod utils;

use backtest::backtest;
use data::{read_ohlcv, save_csv};
use signals::sma_crossover;
use std::io;
use utils::shift_np;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv()?;

    let ticker = std::env::var("TICKER")?;
    let read_dir = std::env::var("READ_DIR")?;
    let save_dir = std::env::var("SAVE_DIR")?;
    let read_filepath = std::path::Path::new(&read_dir).join(format!("{ticker}.csv"));
    let save_filepath = std::path::Path::new(&save_dir).join(format!("{ticker}_result.csv"));

    let ts_data = read_ohlcv(&read_filepath)?;
    println!("Loaded {} OHLCV rows for {ticker}", ts_data.timestamp.len());

    let mut input = String::new();

    println!("Enter execution prices:");
    io::stdin().read_line(&mut input)?;

    let execution_prices: &[f64] = match input.trim().to_ascii_lowercase().as_str() {
        "o" => &ts_data.open,
        "c" => &ts_data.close,
        _ => return Err("Enter O or C".into()),
    };

    input.clear();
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

    input.clear();
    println!("Enter signals shift (bars):");
    io::stdin().read_line(&mut input)?;
    let signals_shift = input.trim().parse::<isize>()?;
    if signals_shift < 1 {
        return Err("Shift value must be in [1, inf]".into());
    }

    let signals =
        sma_crossover(&ts_data.close, fast_period, slow_period).map_err(std::io::Error::other)?;
    let signals_shifted = shift_np(&signals, signals_shift, false);

    let equity = backtest(
        execution_prices,
        &signals_shifted,
        initial_cash,
        leverage,
        reversed_logic,
    )
    .map_err(std::io::Error::other)?;

    save_csv(
        &ts_data.timestamp,
        &equity,
        &save_filepath,
        &["Date", "Equity"],
    )?;

    Ok(())
}
