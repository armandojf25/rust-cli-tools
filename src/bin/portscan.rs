use clap::Parser;
use std::net::TcpStream;
use std::time::Duration;
use tokio;

#[derive(Parser)]
#[clap(name = "portscan", about = "Scan TCP ports on a host")]
struct Args {
    #[clap(help = "Target host")]
    host: String,
    #[clap(short, long, default_value = "1-1024", help = "Port range (e.g. 1-1024)")]
    ports: String,
    #[clap(short, long, default_value = "500", help = "Timeout in ms")]
    timeout: u64,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let parts: Vec<u16> = args.ports.split('-').map(|p| p.parse().expect("Invalid port")).collect();
    let (start, end) = (parts[0], *parts.get(1).unwrap_or(&parts[0]));
    let timeout = Duration::from_millis(args.timeout);

    println!("Scanning {} ports {}-{}", args.host, start, end);
    let mut open = Vec::new();
    for port in start..=end {
        let addr = format!("{}:{}", args.host, port);
        if TcpStream::connect_timeout(&addr.parse().unwrap(), timeout).is_ok() {
            println!("  Port {} is OPEN", port);
            open.push(port);
        }
    }
    println!("\n{} open ports found", open.len());
}
