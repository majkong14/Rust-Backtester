pub struct Sma {
    period: usize,
}

impl Sma {
    pub fn new(period: usize) -> Self {
        Self { period }
    }

    pub fn period(&self) -> usize {
        self.period
    }

    pub fn calculate(&self, prices: &[f64]) -> Result<Vec<Option<f64>>, &'static str> {
        let mut result: Vec<Option<f64>> = vec![None; prices.len()];

        if self.period == 0 || prices.len() < self.period {
            return Err("Price history must be at least as long as the SMA period");
        }

        for end in (self.period - 1)..prices.len() {
            let start = end + 1 - self.period;
            let window = &prices[start..=end];
            let sum: f64 = window.iter().sum();
            let mean = sum / self.period as f64;
            result[end] = Some(mean);
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::Sma;

    #[test]
    fn calculate_matches_functional_sma() {
        let prices = [1.0, 2.0, 3.0, 4.0, 5.0];

        for period in [1, 3, prices.len()] {
            let actual = Sma::new(period).calculate(&prices);
            let expected = crate::sma::sma(&prices, period);

            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn calculate_rejects_zero_period() {
        assert!(Sma::new(0).calculate(&[1.0, 2.0, 3.0]).is_err());
    }

    #[test]
    fn calculate_rejects_insufficient_history() {
        assert!(Sma::new(4).calculate(&[1.0, 2.0, 3.0]).is_err());
    }

    #[test]
    fn period_returns_configured_period() {
        assert_eq!(Sma::new(5).period(), 5);
    }
}
