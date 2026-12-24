//! The interpreter's limit on integer string conversion (`sys.set_int_max_str_digits`, CPython
//! 3.11, 3.10.7 and 3.9.14 on) and the wording of the `ValueError` it raises.

use crate::error::{Error, ErrorKind, Result};

/// The interpreter's limit on the decimal digits `int()` reads and `str()` writes
/// (`sys.get_int_max_str_digits()`), and how its `ValueError` is worded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntLimit {
    /// 0: no limit (`sys.set_int_max_str_digits(0)`, or an interpreter without one).
    pub max_digits: usize,
    pub wording: LimitWording,
}

/// The three wordings CPython has shipped for the limit's errors (`Objects/longobject.c`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitWording {
    /// 3.9.14 and 3.10.7: `Exceeds the limit (4300) for integer string conversion`.
    Short,
    /// 3.9.15, 3.10.8 and 3.11.0 on: the same, then `; use sys.set_int_max_str_digits() to
    /// increase the limit`.
    Hint,
    /// 3.11.2 and 3.12.0 on: `(4300 digits)`, with the hint.
    Digits,
}

impl LimitWording {
    /// Every wording; the Python layer passes one as its index here.
    pub const ALL: [LimitWording; 3] = [
        LimitWording::Short,
        LimitWording::Hint,
        LimitWording::Digits,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LimitWording::Short => "short",
            LimitWording::Hint => "hint",
            LimitWording::Digits => "digits",
        }
    }
}

impl IntLimit {
    pub const NONE: IntLimit = IntLimit {
        max_digits: 0,
        wording: LimitWording::Digits,
    };

    /// The `ValueError` for `digits` digits, if they exceed the limit; `parsed` is the count
    /// `int()` reports, `None` for `str()`, which reports none.
    pub fn check(self, digits: usize, parsed: bool) -> Result<()> {
        if self.max_digits == 0 || digits <= self.max_digits {
            return Ok(());
        }
        let limit = match self.wording {
            LimitWording::Digits => format!("{} digits", self.max_digits),
            LimitWording::Short | LimitWording::Hint => self.max_digits.to_string(),
        };
        let has = if parsed {
            format!(": value has {digits} digits")
        } else {
            String::new()
        };
        let hint = match self.wording {
            LimitWording::Short => "",
            LimitWording::Hint | LimitWording::Digits => {
                "; use sys.set_int_max_str_digits() to increase the limit"
            }
        };
        Err(Error::new(
            ErrorKind::Value,
            format!("Exceeds the limit ({limit}) for integer string conversion{has}{hint}"),
        ))
    }
}
