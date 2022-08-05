use clap::Parser;
use serde_json::Value;
use std::io::{self, Read};
use colored::*;

#[derive(Parser)]
#[clap(name = "jsonf", about = "Format and colorize JSON")]
struct Args {
    #[clap(short, long, help = "Compact output")]
    compact: bool,
    #[clap(short, long, help = "Sort keys")]
    sort: bool,
}

fn colorize_json(val: &Value, indent: usize) -> String {
    match val {
        Value::Null => "null".dimmed().to_string(),
        Value::Bool(b) => b.to_string().yellow().to_string(),
        Value::Number(n) => n.to_string().cyan().to_string(),
        Value::String(s) => format!("\"{}\"", s).green().to_string(),
        Value::Array(arr) => {
            if arr.is_empty() { return "[]".to_string(); }
            let items: Vec<String> = arr.iter().map(|v| format!("{}{}", " ".repeat(indent + 2), colorize_json(v, indent + 2))).collect();
            format!("[\n{}\n{}]", items.join(",\n"), " ".repeat(indent))
        }
        Value::Object(map) => {
            if map.is_empty() { return "{}".to_string(); }
            let items: Vec<String> = map.iter().map(|(k, v)| format!("{}{}: {}", " ".repeat(indent + 2), format!("\"{}\"", k).blue(), colorize_json(v, indent + 2))).collect();
            format!("{{\n{}\n{}}}", items.join(",\n"), " ".repeat(indent))
        }
    }
}

fn main() {
    let args = Args::parse();
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("Failed to read stdin");
    let val: Value = serde_json::from_str(&input).expect("Invalid JSON");
    if args.compact {
        println!("{}", serde_json::to_string(&val).unwrap());
    } else {
        println!("{}", colorize_json(&val, 0));
    }
}
