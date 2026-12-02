mod reader;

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

    println!("Version: {}", version);
    println!("Number of Inputs: {}", input_count);
}