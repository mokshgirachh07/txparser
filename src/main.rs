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

    match r.read_u32_le() {
        Some(version) => println!("Version: {}", version),
        None => {
            eprintln!("Too Short: need 4 bytes for version");
            std::process::exit(1);
        }
    }
}