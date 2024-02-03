
#[derive(Clone, Debug)]
pub struct ByteStringNumber(Vec<u8>);

impl ByteStringNumber {
    pub fn from_unchecked(vec: Vec<u8>) -> Self {
        Self(vec)
    }
}

impl AsRef<[u8]> for ByteStringNumber {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

#[derive(Clone, Debug)]
pub struct ByteStringNumberVClock(pub ByteStringNumber);
