use std::cmp::Ordering;
use std::fmt;
use std::num::ParseIntError;
use std::str::FromStr;

use encoded_num::{EncodedBigUInt, EncodedNumError};
use rkyv::{Archive, Deserialize, Serialize};
use thiserror::Error;

/// Error type for ByteStringNumber operations
#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum ByteStringNumberError {
    #[error("empty input")]
    Empty,
    #[error("invalid byte: {0} (expected ASCII digit)")]
    InvalidByte(u8),
    #[error("invalid leading zeros")]
    LeadingZeros,
    #[error("parse error: {0}")]
    ParseError(#[from] ParseIntError),
    #[error("invalid UTF-8")]
    InvalidUtf8,
}

// Manual impl because Utf8Error doesn't implement Clone/PartialEq
impl From<std::str::Utf8Error> for ByteStringNumberError {
    fn from(_: std::str::Utf8Error) -> Self {
        Self::InvalidUtf8
    }
}

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Eq, Clone, Hash)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct ByteStringNumber(Vec<u8>);

impl ByteStringNumber {
    /// Creates a ByteStringNumber without validating the input.
    ///
    /// # Safety
    /// The caller must ensure that `vec` contains only ASCII digits (b'0'..=b'9')
    /// and has no invalid leading zeros.
    pub fn from_unchecked(vec: Vec<u8>) -> Self {
        Self(vec)
    }

    /// Creates a ByteStringNumber with validation.
    ///
    /// Returns an error if:
    /// - The input is empty
    /// - The input contains non-ASCII-digit bytes
    /// - The input has leading zeros (except for "0" itself)
    pub fn from_checked(vec: Vec<u8>) -> Result<Self, ByteStringNumberError> {
        if vec.is_empty() {
            return Err(ByteStringNumberError::Empty);
        }

        for &b in &vec {
            if !b.is_ascii_digit() {
                return Err(ByteStringNumberError::InvalidByte(b));
            }
        }

        // Reject leading zeros (except for "0" itself)
        if vec.len() > 1 && vec[0] == b'0' {
            return Err(ByteStringNumberError::LeadingZeros);
        }

        Ok(Self(vec))
    }

    pub fn zero() -> Self {
        ByteStringNumber(vec![b'0'])
    }

    pub fn one() -> Self {
        ByteStringNumber(vec![b'1'])
    }

    /// Returns true if this represents zero
    pub fn is_zero(&self) -> bool {
        self.0 == [b'0']
    }

    /// Returns true if this represents one
    pub fn is_one(&self) -> bool {
        self.0 == [b'1']
    }

    /// Returns the number of digits
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns true if empty (invalid state, shouldn't happen with proper construction)
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the underlying bytes as a string slice
    ///
    /// # Panics
    /// Panics if the bytes are not valid UTF-8 (shouldn't happen with proper construction)
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("ByteStringNumber should contain valid UTF-8")
    }

    /// Returns the underlying bytes as a string slice, or an error if invalid UTF-8
    pub fn try_as_str(&self) -> Result<&str, ByteStringNumberError> {
        std::str::from_utf8(&self.0).map_err(|_| ByteStringNumberError::InvalidUtf8)
    }
}

impl Default for ByteStringNumber {
    fn default() -> Self {
        Self::zero()
    }
}

impl AsRef<[u8]> for ByteStringNumber {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Display for ByteStringNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.try_as_str().map_err(|_| fmt::Error)?;
        write!(f, "{}", s)
    }
}

impl FromStr for ByteStringNumber {
    type Err = ByteStringNumberError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_checked(s.as_bytes().to_vec())
    }
}

// Numeric ordering: compare by length first (longer = larger), then lexicographically
impl PartialOrd for ByteStringNumber {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ByteStringNumber {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.0.len().cmp(&other.0.len()) {
            Ordering::Equal => self.0.cmp(&other.0),
            ord => ord,
        }
    }
}

// Macro to implement TryFrom<ByteStringNumber> for numeric types
macro_rules! impl_try_from_bsn {
    ($($t:ty),+) => {
        $(
            impl TryFrom<ByteStringNumber> for $t {
                type Error = ByteStringNumberError;

                fn try_from(value: ByteStringNumber) -> Result<Self, Self::Error> {
                    let s = std::str::from_utf8(&value.0)?;
                    s.parse::<Self>().map_err(ByteStringNumberError::from)
                }
            }

            impl TryFrom<&ByteStringNumber> for $t {
                type Error = ByteStringNumberError;

                fn try_from(value: &ByteStringNumber) -> Result<Self, Self::Error> {
                    let s = std::str::from_utf8(&value.0)?;
                    s.parse::<Self>().map_err(ByteStringNumberError::from)
                }
            }
        )+
    };
}

impl_try_from_bsn!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);

// Macro to implement From<numeric> for ByteStringNumber
macro_rules! impl_from_numeric {
    ($($t:ty),+) => {
        $(
            impl From<$t> for ByteStringNumber {
                fn from(value: $t) -> Self {
                    let s = value.to_string();
                    ByteStringNumber::from_unchecked(s.into_bytes())
                }
            }
        )+
    };
}

impl_from_numeric!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize);

impl TryFrom<ByteStringNumber> for EncodedBigUInt {
    type Error = ByteStringNumberError;

    fn try_from(value: ByteStringNumber) -> Result<Self, Self::Error> {
        let v: u64 = value.try_into()?;
        Ok(EncodedBigUInt::from(v))
    }
}

impl TryFrom<&ByteStringNumber> for EncodedBigUInt {
    type Error = ByteStringNumberError;

    fn try_from(value: &ByteStringNumber) -> Result<Self, Self::Error> {
        let v: u64 = value.try_into()?;
        Ok(EncodedBigUInt::from(v))
    }
}

impl TryFrom<EncodedBigUInt> for ByteStringNumber {
    type Error = EncodedNumError;

    fn try_from(value: EncodedBigUInt) -> Result<Self, Self::Error> {
        let v: u64 = value.try_into()?;
        Ok(v.into())
    }
}

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Eq, Clone)]
#[rkyv(compare(PartialEq), derive(Debug))]
pub struct ByteStringNumberVClock(pub ByteStringNumber);

#[cfg(test)]
mod tests {
    use super::*;

    // Construction tests
    #[test]
    fn test_zero() {
        let z = ByteStringNumber::zero();
        assert_eq!(z.as_ref(), b"0");
    }

    #[test]
    fn test_one() {
        let o = ByteStringNumber::one();
        assert_eq!(o.as_ref(), b"1");
    }

    #[test]
    fn test_default_is_zero() {
        assert_eq!(ByteStringNumber::default(), ByteStringNumber::zero());
    }

    #[test]
    fn test_from_checked_valid() {
        let bsn = ByteStringNumber::from_checked(b"12345".to_vec()).unwrap();
        assert_eq!(bsn.as_ref(), b"12345");
    }

    #[test]
    fn test_from_checked_single_zero() {
        let bsn = ByteStringNumber::from_checked(b"0".to_vec()).unwrap();
        assert_eq!(bsn.as_ref(), b"0");
    }

    #[test]
    fn test_from_checked_empty_fails() {
        let err = ByteStringNumber::from_checked(vec![]).unwrap_err();
        assert_eq!(err, ByteStringNumberError::Empty);
    }

    #[test]
    fn test_from_checked_invalid_byte_fails() {
        let err = ByteStringNumber::from_checked(b"12a34".to_vec()).unwrap_err();
        assert_eq!(err, ByteStringNumberError::InvalidByte(b'a'));
    }

    #[test]
    fn test_from_checked_leading_zeros_fails() {
        let err = ByteStringNumber::from_checked(b"007".to_vec()).unwrap_err();
        assert_eq!(err, ByteStringNumberError::LeadingZeros);
    }

    #[test]
    fn test_from_str_valid() {
        let bsn: ByteStringNumber = "42".parse().unwrap();
        assert_eq!(bsn.as_ref(), b"42");
    }

    #[test]
    fn test_from_str_invalid() {
        let err = "12.34".parse::<ByteStringNumber>().unwrap_err();
        assert_eq!(err, ByteStringNumberError::InvalidByte(b'.'));
    }

    // Utility method tests
    #[test]
    fn test_is_zero() {
        assert!(ByteStringNumber::zero().is_zero());
        assert!(!ByteStringNumber::one().is_zero());
        assert!(!ByteStringNumber::from(42u64).is_zero());
    }

    #[test]
    fn test_is_one() {
        assert!(ByteStringNumber::one().is_one());
        assert!(!ByteStringNumber::zero().is_one());
        assert!(!ByteStringNumber::from(42u64).is_one());
    }

    #[test]
    fn test_len() {
        assert_eq!(ByteStringNumber::zero().len(), 1);
        assert_eq!(ByteStringNumber::from(123u64).len(), 3);
        assert_eq!(ByteStringNumber::from(1000000u64).len(), 7);
    }

    #[test]
    fn test_as_str() {
        assert_eq!(ByteStringNumber::from(12345u64).as_str(), "12345");
    }

    #[test]
    fn test_display() {
        let bsn = ByteStringNumber::from(9876u64);
        assert_eq!(format!("{}", bsn), "9876");
    }

    // Numeric conversion tests
    #[test]
    fn test_from_u64() {
        let bsn = ByteStringNumber::from(12345u64);
        assert_eq!(bsn.as_ref(), b"12345");
    }

    #[test]
    fn test_to_u64() {
        let bsn = ByteStringNumber::from(12345u64);
        let v: u64 = bsn.try_into().unwrap();
        assert_eq!(v, 12345);
    }

    #[test]
    fn test_to_u64_ref() {
        let bsn = ByteStringNumber::from(12345u64);
        let v: u64 = (&bsn).try_into().unwrap();
        assert_eq!(v, 12345);
    }

    #[test]
    fn test_from_i64_negative() {
        let bsn = ByteStringNumber::from(-42i64);
        assert_eq!(bsn.as_str(), "-42");
    }

    #[test]
    fn test_to_i64_negative() {
        let bsn = ByteStringNumber::from_unchecked(b"-42".to_vec());
        let v: i64 = bsn.try_into().unwrap();
        assert_eq!(v, -42);
    }

    #[test]
    fn test_roundtrip_u32() {
        let original: u32 = 999999;
        let bsn = ByteStringNumber::from(original);
        let back: u32 = bsn.try_into().unwrap();
        assert_eq!(original, back);
    }

    #[test]
    fn test_overflow_u8() {
        let bsn = ByteStringNumber::from(300u64);
        let err = u8::try_from(bsn).unwrap_err();
        assert!(matches!(err, ByteStringNumberError::ParseError(_)));
    }

    // Ordering tests
    #[test]
    fn test_ord_same_length() {
        let a = ByteStringNumber::from(123u64);
        let b = ByteStringNumber::from(456u64);
        assert!(a < b);
    }

    #[test]
    fn test_ord_different_length() {
        let small = ByteStringNumber::from(99u64);
        let large = ByteStringNumber::from(100u64);
        assert!(small < large);
    }

    #[test]
    fn test_ord_equal() {
        let a = ByteStringNumber::from(42u64);
        let b = ByteStringNumber::from(42u64);
        assert_eq!(a.cmp(&b), Ordering::Equal);
    }

    #[test]
    fn test_sorting() {
        let mut nums: Vec<ByteStringNumber> = vec![
            ByteStringNumber::from(100u64),
            ByteStringNumber::from(5u64),
            ByteStringNumber::from(50u64),
            ByteStringNumber::from(1000u64),
        ];
        nums.sort();

        let expected: Vec<u64> = nums.iter().map(|n| u64::try_from(n).unwrap()).collect();
        assert_eq!(expected, vec![5, 50, 100, 1000]);
    }

    // Hash test (for use in HashMap/HashSet)
    #[test]
    fn test_hash_in_set() {
        use std::collections::HashSet;

        let mut set = HashSet::new();
        set.insert(ByteStringNumber::from(1u64));
        set.insert(ByteStringNumber::from(2u64));
        set.insert(ByteStringNumber::from(1u64)); // duplicate

        assert_eq!(set.len(), 2);
        assert!(set.contains(&ByteStringNumber::from(1u64)));
    }

    // Clone test
    #[test]
    fn test_clone() {
        let a = ByteStringNumber::from(42u64);
        let b = a.clone();
        assert_eq!(a, b);
    }

    // Error display test
    #[test]
    fn test_error_display() {
        assert_eq!(ByteStringNumberError::Empty.to_string(), "empty input");
        assert_eq!(
            ByteStringNumberError::InvalidByte(b'x').to_string(),
            "invalid byte: 120 (expected ASCII digit)"
        );
        assert_eq!(
            ByteStringNumberError::LeadingZeros.to_string(),
            "invalid leading zeros"
        );
    }
}
