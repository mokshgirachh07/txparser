use crate::reader::Reader;
use sha2::{Digest, Sha256};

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

pub fn parse_input(r: &mut Reader) -> Option<TxInput> {
    let prev_txid = r.read_bytes(32)?.to_vec();
    let vout = r.read_u32_le()?;
    let script_len = r.read_varint()? as usize;
    let script_sig = r.read_bytes(script_len)?.to_vec();
    let sequence = r.read_u32_le()?;

    Some(TxInput {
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

pub fn parse_output(r: &mut Reader) -> Option<TxOutput> {
    let value = r.read_u64_le()?;
    let script_len = r.read_varint()? as usize;
    let script_pubkey = r.read_bytes(script_len)?.to_vec();

    Some(TxOutput {
        value,
        script_pubkey,
    })
}

pub fn format_btc(sats: u64) -> String {
    format!("{}.{:08}", sats / 100_000_000, sats % 100_000_000)
}

pub fn parse_witness(r: &mut Reader) -> Option<Vec<Vec<u8>>> {
    let item_count = r.read_varint()?;
    let mut items = Vec::new();
    for _ in 0..item_count {
        let len = r.read_varint()? as usize;
        items.push(r.read_bytes(len)?.to_vec());
    }
    Some(items)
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
}