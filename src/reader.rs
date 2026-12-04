pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self {data, pos: 0}

    }

    pub fn read_bytes(&mut self, n: usize) -> Option<&'a  [u8]> {
        if n > self.data.len() - self.pos {
            return None;
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Some(slice)
    }

    pub fn read_u32_le(&mut self) -> Option<u32> {
        let b = self.read_bytes(4)?;
        Some(u32::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn read_u8(&mut self) -> Option<u8> {
        let b = self.read_bytes(1)?;
        Some(b[0])
    }

    pub fn read_u16_le(&mut self) -> Option<u16> {
        let b =self.read_bytes(2)?;
        Some(u16::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn read_u64_le(&mut self) -> Option<u64> {
        let b = self.read_bytes(8)?;
        Some(u64::from_le_bytes(b.try_into().unwrap()))
    }

    pub fn read_varint(&mut self) -> Option<u64> {
        let first = self.read_u8()?;
        match first {
            0xfd => Some(self.read_u16_le()? as u64),
            0xfe => Some(self.read_u32_le()? as u64),
            0xff => Some(self.read_u64_le()?),
            n => Some(n as u64),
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
        assert_eq!(r.read_varint(), Some(106));
    }

    #[test]
    fn varint_two_bytes() {
        let mut r = Reader::new(&[0xfd, 0x2d, 0x01]);
        assert_eq!(r.read_varint(), Some(301));
    }

    #[test]
    fn varint_missing_bytes() {
        let mut r = Reader::new(&[0xfd, 0x2d]);
        assert_eq!(r.read_varint(), None);
    }
}