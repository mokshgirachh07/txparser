mod reader;
mod tx;

use reader::Reader;
use std::env;

fn fail(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(1);
}

fn main(){
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: txparse <raw_tx_hex>");
        std::process::exit(1);
    }

    let bytes = match hex::decode(&args[1]) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("invalid hex: {}", e);
            std::process::exit(1);
        }

    };

    println!("Decoded {} bytes", bytes.len());

    let mut r = reader::Reader::new(&bytes);

    let version = match r.read_u32_le() {
        Some(v) => v,
        None => {
            eprintln!("Too short: need 4 bytes for the version");
            std::process::exit(1);
        }
    };

    let count_start = r.position();

    let mut input_count = match r.read_varint() {
        Some (n) => n,
        None => fail("Too short: could not read the input count"),
            
    };

    let mut segwit = false;
    let mut body_start = count_start;
    if input_count == 0 {
        let flag = match r.read_u8() {
            Some(f) => f,
            None => fail("Too short: cound not read the segwit flag"),
        };
        if flag != 1 {
            fail("Invalid Transaction: zero inputs and Segwit flag is not 1");
        }
        segwit = true;
        body_start = r.position();
        input_count = match r.read_varint() {
            Some(n) => n,
            None => fail("Too short: could not read the input count"),
        };
    }

    let mut inputs = Vec::new();
    for i in 0..input_count {
        match tx::parse_input(&mut r) {
            Some(inp) => inputs.push(inp),
            None => {
                eprintln!("Could not read input {}", i);
                std::process::exit(1);
            }
        }
    }

    let output_count = match r.read_varint() {
        Some(n) => n,
        None => {
            eprintln!("Too short: could not read the output count");
            std::process::exit(1);
        }
    };

    let mut outputs = Vec::new();
    for i in 0..output_count {
        match tx::parse_output(&mut r) {
            Some(out) => outputs.push(out),
            None => {
                eprintln!("Could not read output {}", i);
                std::process::exit(1);
            }
        }
    }

    let body_end = r.position();
    let mut witnesses = Vec::new();
    if segwit {
        for i in 0..input_count {
            match tx::parse_witness(&mut r) {
                Some(w) => witnesses.push(w),
                None => fail(&format!("Could not read witness for input {}", i)),
            }
        }
    }

    let locktime = match r.read_u32_le() {
        Some(v) => v,
        None => {
            eprintln!("Too short: could not read locktime");
            std::process::exit(1);
        }
    };

    println!("Version: {}", version);
    println!("Segwit: {}", if segwit { "yes" } else { "no" });
    println!("Number of inputs: {}", input_count);
    for (i, inp) in inputs.iter().enumerate() {
        println!("Input {}:", i);
        println!(" prev txid: {}", inp.txid_hex());
        println!(" vout: {}", inp.vout);
        println!(
            " scriptSig: {} bytes ({})",
            inp.script_sig.len(),
            hex::encode(&inp.script_sig)

        );
        println!(" sequence: 0x{:08x}", inp.sequence);

        if segwit {
            for (j, item) in witnesses[i].iter().enumerate() {
                println!(" witness[{}]: {} bytes ({})", j, item.len(), hex::encode(item));
            }
        }
    }

    println!("Number of Outputs: {}", output_count);
    for (i, out) in outputs.iter().enumerate() {
        println!("Output {}:", i);
        println!(
            " value: {} sats ({} BTC)",
            out.value,
            tx::format_btc(out.value)
        );
        println!(
            " scriptPubKey: {} bytes ({})",
            out.script_pubkey.len(),
            hex::encode(&out.script_pubkey)
        );
        println!(" type: {}", tx::script_type(&out.script_pubkey));
    }
    println!("Locktime: {}", locktime);

    let mut base_bytes = Vec::new();
    base_bytes.extend_from_slice(&bytes[0..4]);
    base_bytes.extend_from_slice(&bytes[body_start..body_end]);
    base_bytes.extend_from_slice(&bytes[bytes.len() - 4..]);

    let total_size = bytes.len();
    let base_size = base_bytes.len();
    let weight = base_size * 3 + total_size;
    let vsize = (weight + 3) / 4;

    println!("txid: {}", tx::hash_to_hex(&base_bytes));
    println!("wtxid: {}", tx::hash_to_hex(&bytes));
    println!("Size: {} bytes", total_size);
    println!("Weight: {}", weight);
    println!("vsize: {}", vsize);

    if r.remaining() != 0 {
        println!("Warning: {} unread bytes at the end", r.remaining());
    }
    
}