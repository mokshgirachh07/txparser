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

    let locktime = match r.read_u32_le() {
        Some(v) => v,
        None => {
            eprintln!("Too short: could not read locktime");
            std::process::exit(1);
        }
    };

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
    }
    println!("Locktime: {}", locktime);

    if r.remaining() != 0 {
        println!("Warning: {} unread bytes at the end", r.remaining());
    }
    
}