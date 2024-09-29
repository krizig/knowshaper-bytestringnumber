use std::num::ParseIntError;

use encoded_num::{EncodedBigUInt, EncodedNumError};
use rkyv::{Archive, Deserialize, Serialize};

#[derive(Archive, Deserialize, Serialize, Debug, PartialEq, Eq, Clone)]
#[archive(compare(PartialEq), check_bytes)]
pub struct ByteStringNumber(Vec<u8>);

impl ByteStringNumber {
    pub fn from_unchecked(vec: Vec<u8>) -> Self {
        Self(vec)
    }

    pub fn zero() -> Self {
        ByteStringNumber(vec![48u8])
    }

    pub fn one() -> Self {
        ByteStringNumber(vec![49u8])
    }
}

impl AsRef<[u8]> for ByteStringNumber {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl TryFrom<ByteStringNumber> for u64 {
    type Error = ParseIntError;

    fn try_from(value: ByteStringNumber) -> Result<Self, Self::Error> {
        let num_string = String::from_utf8_lossy(&value.0);
        num_string.parse::<Self>()
    }
}

impl TryFrom<&ByteStringNumber> for u64 {
    type Error = ParseIntError;

    fn try_from(value: &ByteStringNumber) -> Result<Self, Self::Error> {
        let num_string = String::from_utf8_lossy(&value.0);
        num_string.parse::<Self>()
    }
}

impl From<u64> for ByteStringNumber {
    fn from(value: u64) -> Self {
        let s = format!("{}", value);
        ByteStringNumber::from_unchecked(s.as_bytes().to_vec())
    }
}

impl TryFrom<ByteStringNumber> for EncodedBigUInt {
    type Error = ParseIntError;

    fn try_from(value: ByteStringNumber) -> Result<Self, Self::Error> {
        let v: u64 = value.try_into()?;
        Ok(EncodedBigUInt::from(v))
    }
}

impl TryFrom<&ByteStringNumber> for EncodedBigUInt {
    type Error = ParseIntError;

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
#[archive(compare(PartialEq), check_bytes)]
pub struct ByteStringNumberVClock(pub ByteStringNumber);
