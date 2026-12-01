use std::io;
use std::path::Path;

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

    pub fn to_csv(&self, filepath: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let headers = [
            "initial_cash",
            "leverage",
            "fast_period",
            "slow_period",
            "signals_shift",
            "exec_prices",
            "reversed_logic",
        ];

        let mut writer = csv::Writer::from_path(filepath)?;
        writer.write_record(headers)?;

        writer.write_record(&[
            self.initial_cash.to_string(),
            self.leverage.to_string(),
            self.fast_period.to_string(),
            self.slow_period.to_string(),
            self.signals_shift.to_string(),
            self.exec_prices.to_string(),
            self.reversed_logic.to_string(),
        ])?;

        writer.flush()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::RunConfig;
    use std::fs;

    #[test]
    fn to_csv_writes_headers_and_config_values() {
        let config = RunConfig {
            initial_cash: 1_000.0,
            leverage: 1.5,
            fast_period: 10,
            slow_period: 30,
            signals_shift: 1,
            exec_prices: 'o',
            reversed_logic: false,
        };
        let filepath = std::env::temp_dir().join(format!(
            "rust_backtester_run_config_{}.csv",
            std::process::id()
        ));

        let _ = fs::remove_file(&filepath);
        config
            .to_csv(&filepath)
            .expect("config CSV should be saved");

        let mut reader = csv::Reader::from_path(&filepath).expect("saved CSV should be readable");
        let headers = reader.headers().expect("CSV should have headers");
        assert_eq!(
            headers.iter().collect::<Vec<_>>(),
            vec![
                "initial_cash",
                "leverage",
                "fast_period",
                "slow_period",
                "signals_shift",
                "exec_prices",
                "reversed_logic",
            ]
        );

        let record = reader
            .records()
            .next()
            .expect("CSV should contain a config row")
            .expect("config row should be valid CSV");
        assert_eq!(
            record.iter().collect::<Vec<_>>(),
            vec!["1000", "1.5", "10", "30", "1", "o", "false"]
        );
        assert!(
            reader.records().next().is_none(),
            "CSV should have one data row"
        );

        drop(reader);
        fs::remove_file(filepath).expect("temporary CSV should be removed");
    }
}
