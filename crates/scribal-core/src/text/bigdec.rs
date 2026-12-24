//! Python's unbounded `int`, as far as html2text takes it: list numbers (parsed, stepped by one
//! and printed) and the google_doc nesting depth (floor-divided and used as a repeat count).
//! `str()` obeys the interpreter's digit limit, `sys.get_int_max_str_digits()`.

use super::intlimit::IntLimit;
use crate::error::Result;

/// A signed integer held as decimal digits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigDec {
    negative: bool,
    /// ASCII digits, most significant first, without leading zeros; zero is `"0"`.
    digits: Vec<u8>,
}

impl BigDec {
    /// From a sign and ASCII decimal digits (leading zeros allowed); zero is never negative.
    pub fn new(negative: bool, digits: &[u8]) -> Self {
        let start = digits
            .iter()
            .position(|&d| d != b'0')
            .unwrap_or(digits.len());
        let digits = if start == digits.len() {
            vec![b'0']
        } else {
            digits[start..].to_vec()
        };
        let zero = digits == b"0";
        BigDec {
            negative: negative && !zero,
            digits,
        }
    }

    pub fn zero() -> Self {
        BigDec::new(false, b"0")
    }

    fn is_zero(&self) -> bool {
        self.digits == b"0"
    }

    /// `self += 1`.
    pub fn succ(&mut self) {
        if self.negative {
            self.shrink();
        } else {
            self.grow();
        }
    }

    /// `self -= 1`.
    pub fn pred(&mut self) {
        if self.negative {
            self.grow();
        } else if self.is_zero() {
            *self = BigDec::new(true, b"1");
        } else {
            self.shrink();
        }
    }

    /// Magnitude plus one.
    fn grow(&mut self) {
        for d in self.digits.iter_mut().rev() {
            if *d == b'9' {
                *d = b'0';
            } else {
                *d += 1;
                return;
            }
        }
        self.digits.insert(0, b'1');
    }

    /// Magnitude minus one; the magnitude is not zero.
    fn shrink(&mut self) {
        for d in self.digits.iter_mut().rev() {
            if *d == b'0' {
                *d = b'9';
            } else {
                *d -= 1;
                break;
            }
        }
        *self = BigDec::new(self.negative, &self.digits);
    }

    /// `self // divisor`, rounding toward negative infinity; `divisor` is not zero.
    pub fn floor_div(&self, divisor: i64) -> BigDec {
        let m = u128::from(divisor.unsigned_abs());
        let mut quotient = Vec::with_capacity(self.digits.len());
        let mut rem = 0u128;
        for &d in &self.digits {
            rem = rem * 10 + u128::from(d - b'0');
            quotient.push(b'0' + (rem / m) as u8);
            rem %= m;
        }
        let mut q = BigDec::new(self.negative != (divisor < 0), &quotient);
        if rem != 0 && self.negative != (divisor < 0) {
            q.pred();
        }
        q
    }

    /// The value, when it fits in an `i64`.
    pub fn to_i64(&self) -> Option<i64> {
        let magnitude = std::str::from_utf8(&self.digits)
            .ok()?
            .parse::<u64>()
            .ok()?;
        if self.negative {
            0i64.checked_sub_unsigned(magnitude)
        } else {
            i64::try_from(magnitude).ok()
        }
    }

    /// `str(self)`.
    pub fn to_str(&self, limit: IntLimit) -> Result<String> {
        limit.check(self.digits.len(), false)?;
        let sign = if self.negative { "-" } else { "" };
        Ok(format!("{sign}{}", String::from_utf8_lossy(&self.digits)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::intlimit::LimitWording;

    fn n(s: &str) -> BigDec {
        let (neg, d) = s.strip_prefix('-').map_or((false, s), |d| (true, d));
        BigDec::new(neg, d.as_bytes())
    }

    fn show(b: &BigDec) -> String {
        b.to_str(IntLimit::NONE).unwrap()
    }

    #[test]
    fn steps_by_one_across_zero_and_carries() {
        let mut b = n("-2");
        let mut seen = Vec::new();
        for _ in 0..4 {
            b.succ();
            seen.push(show(&b));
        }
        assert_eq!(seen, ["-1", "0", "1", "2"]);
        let mut b = n("9223372036854775807");
        b.succ();
        assert_eq!(show(&b), "9223372036854775808");
        let mut b = n("-1000");
        b.pred();
        assert_eq!(show(&b), "-1001");
        let mut b = n("100");
        b.pred();
        assert_eq!(show(&b), "99");
        assert_eq!(show(&n("-000")), "0");
    }

    #[test]
    fn floor_division_rounds_down_like_python() {
        for (a, d, q) in [
            ("7", 2, "3"),
            ("-7", 2, "-4"),
            ("7", -2, "-4"),
            ("-7", -2, "3"),
            ("-6", 2, "-3"),
            (
                "123456789012345678901234567890",
                36,
                "3429355250342935525034293552",
            ),
        ] {
            assert_eq!(show(&n(a).floor_div(d)), q, "{a} // {d}");
        }
        assert_eq!(n("1").floor_div(i64::MIN).to_i64(), Some(-1));
    }

    #[test]
    fn str_obeys_the_digit_limit() {
        let at = |max_digits, wording| IntLimit {
            max_digits,
            wording,
        };
        assert_eq!(
            n("-12345").to_str(at(5, LimitWording::Digits)).unwrap(),
            "-12345"
        );
        let hint = "; use sys.set_int_max_str_digits() to increase the limit";
        for (wording, want) in [
            (
                LimitWording::Short,
                "Exceeds the limit (5) for integer string conversion".to_owned(),
            ),
            (
                LimitWording::Hint,
                format!("Exceeds the limit (5) for integer string conversion{hint}"),
            ),
            (
                LimitWording::Digits,
                format!("Exceeds the limit (5 digits) for integer string conversion{hint}"),
            ),
        ] {
            assert_eq!(
                n("123456").to_str(at(5, wording)).unwrap_err().message,
                want
            );
        }
        assert_eq!(
            at(5, LimitWording::Short)
                .check(7, true)
                .unwrap_err()
                .message,
            "Exceeds the limit (5) for integer string conversion: value has 7 digits"
        );
        assert_eq!(n("-9223372036854775808").to_i64(), Some(i64::MIN));
        assert_eq!(n("9223372036854775808").to_i64(), None);
    }
}
