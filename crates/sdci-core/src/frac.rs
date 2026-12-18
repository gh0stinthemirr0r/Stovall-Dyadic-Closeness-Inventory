//! Exact rational values and the display rounding rule.

use std::fmt;

/// A signed rational with a positive denominator.
///
/// Every reported value keeps an integer numerator and denominator until it is
/// rendered. Nothing is recomputed from a rounded display.
#[derive(Clone, Copy)]
pub struct Frac {
    num: i64,
    den: i64,
}

impl Frac {
    /// # Panics
    /// Panics if `den` is not positive. Callers divide by counts that are
    /// already known to be at least one.
    pub const fn new(num: i64, den: i64) -> Self {
        assert!(den > 0, "denominator must be positive");
        Self { num, den }
    }

    pub const fn numerator(&self) -> i64 {
        self.num
    }

    pub const fn denominator(&self) -> i64 {
        self.den
    }

    /// Rounds half away from zero at the second decimal, without binary floats.
    ///
    /// The absolute numerator times 100 is divided with integer quotient and
    /// remainder. One is added when twice the remainder reaches the
    /// denominator. The sign is restored and negative zero is suppressed.
    pub fn display(&self) -> String {
        let scaled = self.num.unsigned_abs() as u128 * 100;
        let den = self.den as u128;
        let mut hundredths = scaled / den;
        if 2 * (scaled % den) >= den {
            hundredths += 1;
        }
        let sign = if self.num < 0 && hundredths != 0 {
            "-"
        } else {
            ""
        };
        format!("{sign}{}.{:02}", hundredths / 100, hundredths % 100)
    }

    /// The reduced fraction as `n/d`, or `n` for a whole number.
    ///
    /// Matches how Python prints a `Fraction`, for comparison with the
    /// reference scorer in exact mode.
    pub fn exact(&self) -> String {
        let divisor = gcd(self.num.unsigned_abs(), self.den.unsigned_abs()).max(1) as i64;
        let (num, den) = (self.num / divisor, self.den / divisor);
        if den == 1 {
            num.to_string()
        } else {
            format!("{num}/{den}")
        }
    }
}

const fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl PartialEq for Frac {
    fn eq(&self, other: &Self) -> bool {
        i128::from(self.num) * i128::from(other.den) == i128::from(other.num) * i128::from(self.den)
    }
}

impl Eq for Frac {}

impl fmt::Debug for Frac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Frac(_)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_half_away_from_zero() {
        assert_eq!(Frac::new(1, 8).display(), "0.13"); // 0.125
        assert_eq!(Frac::new(-1, 8).display(), "-0.13");
        assert_eq!(Frac::new(1, 200).display(), "0.01"); // 0.005
        assert_eq!(Frac::new(-1, 200).display(), "-0.01");
        assert_eq!(Frac::new(49, 6).display(), "8.17");
        assert_eq!(Frac::new(145, 18).display(), "8.06");
        assert_eq!(Frac::new(584, 72).display(), "8.11");
    }

    #[test]
    fn suppresses_negative_zero() {
        assert_eq!(Frac::new(-1, 1000).display(), "0.00");
        assert_eq!(Frac::new(0, 7).display(), "0.00");
    }

    #[test]
    fn pads_whole_numbers() {
        assert_eq!(Frac::new(24, 3).display(), "8.00");
        assert_eq!(Frac::new(10, 1).display(), "10.00");
    }

    #[test]
    fn exact_matches_python_fraction_strings() {
        assert_eq!(Frac::new(294, 36).exact(), "49/6");
        assert_eq!(Frac::new(24, 3).exact(), "8");
        assert_eq!(Frac::new(0, 9).exact(), "0");
        assert_eq!(Frac::new(-6, 12).exact(), "-1/2");
    }

    #[test]
    fn equality_ignores_representation() {
        assert_eq!(Frac::new(1, 2), Frac::new(6, 12));
        assert_ne!(Frac::new(1, 2), Frac::new(1, 3));
    }
}
