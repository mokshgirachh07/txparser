use sha2::{Digest, Sha256};
use crate::reader::{ParseError, Reader};

pub struct TxInput {
    pub prev_txid: Vec<u8>,
    pub vout: u32,
    pub script_sig: Vec<u8>,
    pub sequence: u32,

}

impl TxInput {
    pub fn txid_hex(&self) -> String {
        let mut b = self.prev_txid.clone();
        b.reverse();
        hex::encode(b)
    }
}

pub fn parse_input(r: &mut Reader) -> Result<TxInput, ParseError> {
    let prev_txid = r.read_bytes(32)?.to_vec();
    let vout = r.read_u32_le()?;
    let script_len = r.read_varint()? as usize;
    let script_sig = r.read_bytes(script_len)?.to_vec();
    let sequence = r.read_u32_le()?;

    Ok(TxInput {
        prev_txid,
        vout,
        script_sig,
        sequence,
    })
}

pub struct TxOutput {
    pub value: u64,
    pub script_pubkey: Vec<u8>,
}

pub fn parse_output(r: &mut Reader) -> Result<TxOutput, ParseError> {
    let value = r.read_u64_le()?;
    let script_len = r.read_varint()? as usize;
    let script_pubkey = r.read_bytes(script_len)?.to_vec();

    Ok(TxOutput {
        value,
        script_pubkey,
    })
}

pub fn format_btc(sats: u64) -> String {
    format!("{}.{:08}", sats / 100_000_000, sats % 100_000_000)
}

pub fn parse_witness(r: &mut Reader) -> Result<Vec<Vec<u8>>, ParseError> {
    let item_count = r.read_varint()?;
    let mut items = Vec::new();
    for _ in 0..item_count {
        let len = r.read_varint()? as usize;
        items.push(r.read_bytes(len)?.to_vec());
    }
    Ok(items)
}

pub fn double_sha256(data: &[u8]) -> Vec<u8> {
    let first = Sha256::digest(data);
    Sha256::digest(first).to_vec()
}

pub fn hash_to_hex(data: &[u8]) -> String {
    let mut h = double_sha256(data);
    h.reverse();
    hex::encode(h)
}

pub fn script_type(s: &[u8]) -> &'static str {
    if s.len() == 25 && s[0] == 0x76 && s[1] == 0xa9 && s[2] == 0x14 && s[23] == 0x88 && s[24] == 0xac {
        "P2PKH"
    } else if s.len() == 23 && s[0] == 0xa9 && s[1] == 0x14 && s[22] == 0x87 {
        "P2SH"
    } else if s.len() == 22 && s[0] == 0x00 && s[1] == 0x14 {
        "P2WPKH"
    } else if s.len() == 34 && s[0] == 0x00 && s[1] == 0x20 {
        "P2WSH"
    } else if s.len() == 34 && s[0] == 0x51 && s[1] == 0x20 {
        "P2TR"
    } else if !s.is_empty() && s[0] == 0x6a {
        "OP_RETURN"
    } else {
        "Unknown"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bts() {
        assert_eq!(format_btc(50_000_000), "0.50000000");
        assert_eq!(format_btc(1_000), "0.00001000");
        assert_eq!(format_btc(150_000_000), "1.50000000");
    }

    #[test]
    fn double_sha256_of_hello() {
        assert_eq!(
            hex::encode(double_sha256(b"hello")),
            "9595c9df90075148eb06860365df33584b75bff782a510c6cd4883a419833d50"
        );
    }

        #[test]
    fn detects_script_types() {
        let mut p2pkh = vec![0x76, 0xa9, 0x14];
        p2pkh.extend_from_slice(&[0x11; 20]);
        p2pkh.extend_from_slice(&[0x88, 0xac]);
        assert_eq!(script_type(&p2pkh), "P2PKH");

        let mut p2wpkh = vec![0x00, 0x14];
        p2wpkh.extend_from_slice(&[0x22; 20]);
        assert_eq!(script_type(&p2wpkh), "P2WPKH");

        let mut p2tr = vec![0x51, 0x20];
        p2tr.extend_from_slice(&[0x33; 32]);
        assert_eq!(script_type(&p2tr), "P2TR");

        assert_eq!(script_type(&[0x6a, 0x01, 0x02]), "OP_RETURN");
        assert_eq!(script_type(&[]), "Unknown");
    }
}