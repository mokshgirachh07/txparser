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

    if bytes.len() < 4 {
        eprintln!("Too Short: needs at least 4 bytes for version");
        std::process::exit(1);

    }

    let version = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    println!("Version: {}", version);
}