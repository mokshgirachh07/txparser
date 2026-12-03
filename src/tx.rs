use crate::reader::Reader;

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