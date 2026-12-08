use crate::indicators::Sma;
use std::cmp::max;

pub struct SmaCrossover<'a> {
    fast_sma: &'a Sma,
    slow_sma: &'a Sma,
}

impl<'a> SmaCrossover<'a> {
    pub fn new(fast_ma: &'a Sma, slow_ma: &'a Sma) -> Self {
        Self {
            fast_sma: fast_ma,
            slow_sma: slow_ma,
        }
    }

    pub fn calculate(&self, prices: &[f64]) -> Result<Vec<bool>, &'static str> {
        let mut result = vec![false; prices.len()];

        if prices.len() < max(self.fast_sma.period(), self.slow_sma.period()) {
            return Err(
                "Length of prices supplied must be equal or bigger than the MAX(fast_period, slow_period))",
            );
        }

        let fast_sma = self.fast_sma.calculate(prices)?;
        let slow_sma = self.slow_sma.calculate(prices)?;

        for (i, (fast, slow)) in fast_sma.iter().zip(&slow_sma).enumerate() {
            result[i] = match (fast, slow) {
                (Some(fast), Some(slow)) => *fast > *slow,
                _ => false,
            };
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::SmaCrossover;
    use crate::indicators::Sma;

    #[test]
    fn calculate_matches_functional_sma_crossover() {
        let fixtures: [&[f64]; 4] = [
            &[1.0, 2.0, 3.0, 2.0, 1.0, 2.0, 3.0],
            &[1.0, 2.0, 3.0, 4.0, 5.0],
            &[5.0, 4.0, 3.0, 2.0, 1.0],
            &[3.0, 3.0, 3.0, 3.0, 3.0],
        ];

        let fast_sma = Sma::new(2);
        let slow_sma = Sma::new(3);
        let crossover = SmaCrossover::new(&fast_sma, &slow_sma);

        for prices in fixtures {
            let actual = crossover.calculate(prices);
            let expected = crate::sma_crossover::sma_crossover(prices, 2, 3);

            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn calculate_rejects_zero_fast_period() {
        let fast_sma = Sma::new(0);
        let slow_sma = Sma::new(3);
        let crossover = SmaCrossover::new(&fast_sma, &slow_sma);

        assert!(crossover.calculate(&[1.0, 2.0, 3.0]).is_err());
    }

    #[test]
    fn calculate_rejects_zero_slow_period() {
        let fast_sma = Sma::new(2);
        let slow_sma = Sma::new(0);
        let crossover = SmaCrossover::new(&fast_sma, &slow_sma);

        assert!(crossover.calculate(&[1.0, 2.0, 3.0]).is_err());
    }

    #[test]
    fn calculate_rejects_insufficient_history() {
        let fast_sma = Sma::new(2);
        let slow_sma = Sma::new(3);
        let crossover = SmaCrossover::new(&fast_sma, &slow_sma);

        assert!(crossover.calculate(&[1.0, 2.0]).is_err());
    }

    #[test]
    fn calculate_rejects_empty_history() {
        let fast_sma = Sma::new(2);
        let slow_sma = Sma::new(3);
        let crossover = SmaCrossover::new(&fast_sma, &slow_sma);

        assert!(crossover.calculate(&[]).is_err());
    }
}
