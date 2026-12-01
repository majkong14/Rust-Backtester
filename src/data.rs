use chrono::NaiveDate;
use std::error::Error;
use std::io::{self, Read};
use std::path::Path;

#[derive(Default)]
pub struct Ohlcv {
    pub timestamp: Vec<NaiveDate>,
    pub open: Vec<f64>,
    pub high: Vec<f64>,
    pub low: Vec<f64>,
    pub close: Vec<f64>,
    pub volume: Vec<f64>,
}

fn validate_headers(headers: &csv::StringRecord) -> io::Result<()> {
    let expected = ["Date", "Open", "High", "Low", "Close", "Volume"];

    for (index, name) in expected.iter().enumerate() {
        if headers.get(index) != Some(*name) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected CSV column {name} at index {index}"),
            ));
        }
    }

    Ok(())
}

fn validate_ohlcv(data: &Ohlcv) -> Result<(), &'static str> {
    let row_count = data.timestamp.len();

    if row_count == 0 {
        return Err("CSV contains no data rows");
    }

    if [
        data.open.len(),
        data.high.len(),
        data.low.len(),
        data.close.len(),
        data.volume.len(),
    ]
    .iter()
    .any(|&length| length != row_count)
    {
        return Err("OHLCV columns must have equal lengths");
    }

    if !data.timestamp.windows(2).all(|dates| dates[0] < dates[1]) {
        return Err("Dates must be strictly increasing");
    }

    for index in 0..row_count {
        let open = data.open[index];
        let high = data.high[index];
        let low = data.low[index];
        let close = data.close[index];
        let volume = data.volume[index];

        if [open, high, low, close, volume]
            .iter()
            .any(|value| !value.is_finite())
        {
            return Err("OHLCV values must be finite");
        }

        if open <= 0.0 || high <= 0.0 || low <= 0.0 || close <= 0.0 {
            return Err("Prices must be positive");
        }

        if volume < 0.0 {
            return Err("Volume must be non-negative");
        }

        if low > open || low > close || low > high || high < open || high < close {
            return Err("OHLC values do not satisfy candle price bounds");
        }
    }

    Ok(())
}

pub fn read_ohlcv(path: &Path) -> Result<Ohlcv, Box<dyn Error>> {
    let reader = csv::Reader::from_path(path)?;
    read_ohlcv_from_reader(reader)
}

fn read_ohlcv_from_reader<R: Read>(mut reader: csv::Reader<R>) -> Result<Ohlcv, Box<dyn Error>> {
    validate_headers(reader.headers()?)?;

    let mut data = Ohlcv::default();

    for row in reader.records() {
        let row = row?;

        let timestamp: NaiveDate = row[0].parse()?;
        let open: f64 = row[1].parse()?;
        let high: f64 = row[2].parse()?;
        let low: f64 = row[3].parse()?;
        let close: f64 = row[4].parse()?;
        let volume: f64 = row[5].parse()?;

        data.timestamp.push(timestamp);
        data.open.push(open);
        data.high.push(high);
        data.low.push(low);
        data.close.push(close);
        data.volume.push(volume);
    }

    validate_ohlcv(&data).map_err(io::Error::other)?;
    Ok(data)
}

pub fn save_csv(
    ts: &[NaiveDate],
    data: &[f64],
    path: &Path,
    headers: &[&str; 2],
) -> Result<(), Box<dyn std::error::Error>> {
    let ts_count = ts.len();

    // parameter and data checks
    {
        if ts_count == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "CSV contains no data rows",
            )
            .into());
        }

        if ts_count != data.len() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Lengths of timestamps and data entries should be equal",
            )
            .into());
        }
    }

    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(headers)?;

    for (ts, val) in ts.iter().zip(data.iter()) {
        writer.write_record(&[ts.to_string(), val.to_string()])?;
    }

    writer.flush()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Ohlcv, read_ohlcv_from_reader, save_csv, validate_ohlcv};
    use chrono::NaiveDate;
    use std::error::Error;
    use std::fs;

    const HEADER: &str = "Date,Open,High,Low,Close,Volume,Unadjusted Close\n";

    fn parse_csv(csv: &str) -> Result<Ohlcv, Box<dyn Error>> {
        read_ohlcv_from_reader(csv::Reader::from_reader(csv.as_bytes()))
    }

    #[test]
    fn reads_all_ohlcv_fields_and_ignores_extra_column() {
        let csv = format!("{HEADER}2024-01-02,10,12,9,11,100,11\n");
        let data = parse_csv(&csv).expect("valid CSV should load");

        assert_eq!(
            data.timestamp,
            [NaiveDate::from_ymd_opt(2024, 1, 2).unwrap()]
        );
        assert_eq!(data.open, [10.0]);
        assert_eq!(data.high, [12.0]);
        assert_eq!(data.low, [9.0]);
        assert_eq!(data.close, [11.0]);
        assert_eq!(data.volume, [100.0]);
    }

    #[test]
    fn rejects_unexpected_headers() {
        let csv = "Date,Close,High,Low,Open,Volume\n2024-01-02,11,12,9,10,100\n";

        assert!(parse_csv(csv).is_err());
    }

    #[test]
    fn rejects_csv_without_data_rows() {
        assert!(parse_csv(HEADER).is_err());
    }

    #[test]
    fn rejects_invalid_date_or_number() {
        let invalid_date = format!("{HEADER}not-a-date,10,12,9,11,100,11\n");
        let invalid_number = format!("{HEADER}2024-01-02,not-a-number,12,9,11,100,11\n");

        assert!(parse_csv(&invalid_date).is_err());
        assert!(parse_csv(&invalid_number).is_err());
    }

    #[test]
    fn rejects_invalid_candle_values() {
        let low_above_open = format!("{HEADER}2024-01-02,10,12,11,11,100,11\n");
        let non_finite_price = format!("{HEADER}2024-01-02,NaN,12,9,11,100,11\n");
        let negative_volume = format!("{HEADER}2024-01-02,10,12,9,11,-1,11\n");

        assert!(parse_csv(&low_above_open).is_err());
        assert!(parse_csv(&non_finite_price).is_err());
        assert!(parse_csv(&negative_volume).is_err());
    }

    #[test]
    fn rejects_duplicate_or_out_of_order_dates() {
        let duplicate =
            format!("{HEADER}2024-01-02,10,12,9,11,100,11\n2024-01-02,10,12,9,11,100,11\n");
        let out_of_order =
            format!("{HEADER}2024-01-03,10,12,9,11,100,11\n2024-01-02,10,12,9,11,100,11\n");

        assert!(parse_csv(&duplicate).is_err());
        assert!(parse_csv(&out_of_order).is_err());
    }

    #[test]
    fn rejects_mismatched_column_lengths() {
        let data = Ohlcv {
            timestamp: vec![NaiveDate::from_ymd_opt(2024, 1, 2).unwrap()],
            open: vec![],
            high: vec![12.0],
            low: vec![9.0],
            close: vec![11.0],
            volume: vec![100.0],
        };

        assert_eq!(
            validate_ohlcv(&data),
            Err("OHLCV columns must have equal lengths")
        );
    }

    #[test]
    fn save_csv_writes_headers_dates_and_values() {
        let dates = [
            NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
            NaiveDate::from_ymd_opt(2024, 1, 3).unwrap(),
        ];
        let equity = [1000.0, 1234.5];
        let headers = ["Date", "Equity"];
        let path =
            std::env::temp_dir().join(format!("rust_backtester_equity_{}.csv", std::process::id()));

        let _ = fs::remove_file(&path);
        save_csv(&dates, &equity, &path, &headers).expect("CSV should be saved");
        let actual = fs::read_to_string(&path).expect("saved CSV should be readable");
        fs::remove_file(&path).expect("temporary CSV should be removed");

        assert_eq!(actual, "Date,Equity\n2024-01-02,1000\n2024-01-03,1234.5\n");
    }

    #[test]
    fn save_csv_returns_error_for_mismatched_lengths() {
        let dates = [NaiveDate::from_ymd_opt(2024, 1, 2).unwrap()];
        let equity = [1000.0, 1100.0];
        let headers = ["Date", "Equity"];
        let path = std::env::temp_dir().join(format!(
            "rust_backtester_invalid_equity_{}.csv",
            std::process::id()
        ));

        let result = save_csv(&dates, &equity, &path, &headers);
        let _ = fs::remove_file(&path);

        assert!(result.is_err());
    }

    #[test]
    fn save_csv_returns_error_for_empty_data() {
        let dates = [];
        let equity = [];
        let headers = ["Date", "Equity"];
        let path = std::env::temp_dir().join(format!(
            "rust_backtester_empty_equity_{}.csv",
            std::process::id()
        ));

        assert!(save_csv(&dates, &equity, &path, &headers).is_err());
    }
}
