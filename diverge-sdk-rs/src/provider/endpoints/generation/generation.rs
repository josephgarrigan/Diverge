//! A generation: a number, written in decimal.

use std::cmp::Ordering;
use std::fmt;

use serde::{Deserialize, Serialize};

/// A generation: a number with no greatest value, written in decimal.
/// The rules:
///
/// 1. **Digits, and nothing else.** One or more of the ASCII digits
///    `0` through `9`: no sign, no space, no separator. However many:
///    there is no longest.
/// 2. **Its value is the number the digits write.** Zeros in front
///    add nothing: `007` is `7`, and is kept as `7`.
/// 3. **Compared by value**, whatever their lengths: `10` is greater
///    than `9`.
/// 4. **A string, on the wire.** A JSON number is read by most as a
///    float or a fixed width, and a generation fits in neither.
///
/// A string that breaks rule 1 is no generation: it does not
/// deserialize, and a request that carries it is malformed.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Generation(String);

impl Generation {
    /// `digits` as a generation, or the rule it breaks.
    pub fn new(digits: impl Into<String>) -> Result<Generation, GenerationError> {
        let digits = digits.into();
        if digits.is_empty() {
            return Err(GenerationError::Empty);
        }
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(GenerationError::NotDigits);
        }
        // Rule 2: kept without the zeros in front.
        let value = digits.trim_start_matches('0');
        Ok(Generation(if value.is_empty() { "0".to_string() } else { value.to_string() }))
    }

    /// The generation one greater than this.
    pub fn next(&self) -> Generation {
        let mut digits = self.0.clone().into_bytes();
        for digit in digits.iter_mut().rev() {
            if *digit == b'9' {
                *digit = b'0';
            } else {
                *digit += 1;
                return Generation(String::from_utf8(digits).unwrap_or_default());
            }
        }
        // Every digit was a nine.
        digits.insert(0, b'1');
        Generation(String::from_utf8(digits).unwrap_or_default())
    }

    /// The digits, with no zeros in front.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A count is a generation: what a clock reads, for one.
impl From<u128> for Generation {
    fn from(value: u128) -> Generation {
        Generation(value.to_string())
    }
}

/// Rule 3: with no zeros in front, the longer is the greater, and of
/// two as long the one that sorts later.
impl Ord for Generation {
    fn cmp(&self, other: &Generation) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.cmp(&other.0))
    }
}

impl PartialOrd for Generation {
    fn partial_cmp(&self, other: &Generation) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl TryFrom<String> for Generation {
    type Error = GenerationError;

    fn try_from(digits: String) -> Result<Self, Self::Error> {
        Generation::new(digits)
    }
}

impl From<Generation> for String {
    fn from(generation: Generation) -> String {
        generation.0
    }
}

impl fmt::Display for Generation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The rule a string broke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationError {
    /// No characters.
    Empty,
    /// A character that is not an ASCII digit.
    NotDigits,
}

impl fmt::Display for GenerationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GenerationError::Empty => f.write_str("a generation is at least one digit"),
            GenerationError::NotDigits => f.write_str("a generation is ASCII digits and nothing else"),
        }
    }
}

impl std::error::Error for GenerationError {}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(digits: &str) -> Generation {
        Generation::new(digits).expect("digits")
    }

    #[test]
    fn digits_and_nothing_else() {
        assert_eq!(Generation::new(""), Err(GenerationError::Empty));
        assert_eq!(Generation::new("-1"), Err(GenerationError::NotDigits));
        assert_eq!(Generation::new("1 "), Err(GenerationError::NotDigits));
        assert_eq!(Generation::new("1.0"), Err(GenerationError::NotDigits));
        assert_eq!(Generation::new("١"), Err(GenerationError::NotDigits));
    }

    #[test]
    fn zeros_in_front_add_nothing() {
        assert_eq!(of("007"), of("7"));
        assert_eq!(of("000").as_str(), "0");
    }

    #[test]
    fn compared_by_value_whatever_the_length() {
        assert!(of("10") > of("9"));
        assert!(of("0010") > of("9"));
        assert!(of("340282366920938463463374607431768211456") > of("340282366920938463463374607431768211455"));
        assert!(of("1766200000000000") < of("1766200000000001"));
    }

    #[test]
    fn the_next_is_one_greater() {
        assert_eq!(of("0").next(), of("1"));
        assert_eq!(of("199").next(), of("200"));
        assert_eq!(of("999").next(), of("1000"));
        assert_eq!(Generation::from(u128::MAX).next(), of("340282366920938463463374607431768211456"));
    }

    #[test]
    fn a_string_on_the_wire() {
        assert_eq!(serde_json::to_string(&of("0042")).expect("serializes"), "\"42\"");
        assert_eq!(serde_json::from_str::<Generation>("\"42\"").expect("deserializes"), of("42"));
        assert!(serde_json::from_str::<Generation>("42").is_err());
        assert!(serde_json::from_str::<Generation>("\"4x\"").is_err());
    }
}
