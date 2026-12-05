use std::fmt;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    UnexpectedEof {
        needed: usize,
        remaining: usize,
        position: usize,
    },
    InvalidSegwitFlag(u8),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::UnexpectedEof { needed, remaining, position } => write!(
                f,
                "unexpected end of data at byte {}: needed {} bytes, only {} left",
                position, needed, remaining
            ),
            ParseError::InvalidSegwitFlag(b) => {
                write!(f, "invalid Segwit flag 0x{:02x} (expected 0x01)", b)
            }
        }
    }
}



pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {data, pos: 0}

    }

    pub fn read_bytes(&mut self, n: usize) -> Result<&'a  [u8], ParseError> {
        let remaining = self.data.len() - self.pos;
        if n > remaining {
            return Err(ParseError::UnexpectedEof {
                needed: n,
                remaining,
                position: self.pos,
            });
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    pub fn read_u32_le(&mut self) -> Result<u32, ParseError> {
        let b = self.read_bytes(4)?;
        Ok(u32::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn read_u8(&mut self) -> Result<u8, ParseError> {
        let b = self.read_bytes(1)?;
        Ok(b[0])
    }

    pub fn read_u16_le(&mut self) -> Result<u16, ParseError> {
        let b =self.read_bytes(2)?;
        Ok(u16::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn read_u64_le(&mut self) -> Result<u64, ParseError> {
        let b = self.read_bytes(8)?;
        Ok(u64::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn read_varint(&mut self) -> Result<u64, ParseError> {
        let first = self.read_u8()?;
        match first {
            0xfd => Ok(self.read_u16_le()? as u64),
            0xfe => Ok(self.read_u32_le()? as u64),
            0xff => Ok(self.read_u64_le()?),
            n => Ok(n as u64),
        }
    }

    pub fn remaining(&self) -> usize {
        self.data.len() - self.pos
    }

    pub fn position(&self) -> usize {
        self.pos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_one_byte() {
        let mut r = Reader::new(&[0x6a]);
        assert_eq!(r.read_varint(), Ok(106));
    }

    #[test]
    fn varint_two_bytes() {
        let mut r = Reader::new(&[0xfd, 0x2d, 0x01]);
        assert_eq!(r.read_varint(), Ok(301));
    }

    #[test]
    fn varint_missing_bytes() {
        let mut r = Reader::new(&[0xfd, 0x2d]);
        assert!(r.read_varint().is_err());
    }

    #[test]
    fn error_reports_position() {
        let mut r = Reader::new(&[1, 2, 3]);
        r.read_bytes(2).unwrap();
        assert_eq!(
            r.read_bytes(4),
            Err(ParseError::UnexpectedEof { needed: 4, remaining: 1, position: 2 })
        );
    }
}