mod reader;
mod tx;

use std::env;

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

    let input_count = match r.read_varint() {
        Some (n) => n,
        None => {
            eprintln!("Too short: could not read the input count");
            std::process::exit(1);
        }
    };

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

    println!("Version: {}", version);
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
    }
}