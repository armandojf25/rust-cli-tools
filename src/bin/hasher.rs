use clap::Parser;
use sha2::{Sha256, Digest};
use std::fs;
use std::io::{self, Read};

#[derive(Parser)]
#[clap(name = "hasher", about = "Calculate SHA-256 hash of files or stdin")]
struct Args {
    #[clap(help = "Files to hash")]
    files: Vec<String>,
}

fn hash_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

fn main() {
    let args = Args::parse();
    if args.files.is_empty() {
        let mut buf = Vec::new();
        io::stdin().read_to_end(&mut buf).expect("Failed to read stdin");
        println!("{}", hash_bytes(&buf));
    } else {
        for file in &args.files {
            match fs::read(file) {
                Ok(data) => println!("{}  {}", hash_bytes(&data), file),
                Err(e) => eprintln!("Error reading {}: {}", file, e),
            }
        }
    }
}
