/// Shifts values without wrapping and fills vacated slots with `fill_value`.
/// Positive `n` shifts right; negative `n` shifts left.
pub fn shift_np<T: Clone>(values: &[T], n: isize, fill_value: T) -> Vec<T> {
    let len = values.len();
    let mut shifted = vec![fill_value; len];

    if n >= 0 {
        let shift = n as usize;
        if shift < len {
            shifted[shift..].clone_from_slice(&values[..len - shift]);
        }
    } else {
        let shift = n.unsigned_abs();
        if shift < len {
            shifted[..len - shift].clone_from_slice(&values[shift..]);
        }
    }

    shifted
}

// tests
#[cfg(test)]
mod tests {
    use super::shift_np;

    #[test]
    fn shift_np_positive_moves_values_right_and_fills_front() {
        let values = [true, true, false];

        assert_eq!(shift_np(&values, 1, false), [false, true, true]);
    }

    #[test]
    fn shift_np_negative_moves_values_left_and_fills_back() {
        let values = [1, 2, 3, 4];

        assert_eq!(shift_np(&values, -2, 0), [3, 4, 0, 0]);
    }

    #[test]
    fn shift_np_zero_preserves_values() {
        let values = [1, 2, 3];

        assert_eq!(shift_np(&values, 0, 0), values);
    }

    #[test]
    fn shift_np_at_least_as_large_as_input_fills_all_values() {
        let values = [1, 2, 3];

        assert_eq!(shift_np(&values, 3, 0), [0, 0, 0]);
        assert_eq!(shift_np(&values, -3, 0), [0, 0, 0]);
    }

    #[test]
    fn shift_np_empty_input_stays_empty() {
        let values: [bool; 0] = [];

        assert_eq!(shift_np(&values, 1, false), []);
    }
}
