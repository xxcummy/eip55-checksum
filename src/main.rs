mod checksum;
mod keccak;

use std::io::{self, BufRead, BufReader};

const USAGE: &str = r#"Usage:
  address-checksum <address>
  address-checksum checksum <address>
  address-checksum --stdin
  address-checksum --help

Reads one address argument or a batch of addresses from standard input."#;

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{USAGE}");
        return 2;
    }
    match args[0].as_str() {
        "-h" | "--help" => {
            println!("{USAGE}");
            0
        }
        "--stdin" => process_stdin(),
        "checksum" => {
            if args.len() != 2 {
                eprintln!("checksum expects exactly one address");
                return 2;
            }
            print_one(&args[1])
        }
        value => {
            if args.len() != 1 {
                eprintln!("unexpected extra arguments");
                return 2;
            }
            print_one(value)
        }
    }
}

fn print_one(value: &str) -> i32 {
    match checksum::checksum_address(value) {
        Ok(address) => {
            println!("{address}");
            0
        }
        Err(error) => {
            eprintln!("error: {error}");
            1
        }
    }
}

fn process_stdin() -> i32 {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());
    let mut failed = false;
    for line in reader.lines() {
        match line {
            Ok(raw) => {
                let value = raw.trim();
                if value.is_empty() {
                    continue;
                }
                match checksum::checksum_address(value) {
                    Ok(address) => println!("{address}"),
                    Err(error) => {
                        eprintln!("{value}: {error}");
                        failed = true;
                    }
                }
            }
            Err(error) => {
                eprintln!("failed to read stdin: {error}");
                failed = true;
                break;
            }
        }
    }
    if failed { 1 } else { 0 }
}
