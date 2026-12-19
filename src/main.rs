#![allow(unused)]
mod utils;
mod bufreader;
mod scanner;
mod ast;
mod parser;

use std::env;
use std::fs;

use crate::scanner::Scanner;

fn main() -> utils::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Error: No input file");
        std::process::exit(1);
    }

    let filename = &args[1];
    let content = fs::read_to_string(filename)?;
    
    let mut scanner = Scanner::new(&content);

    let tokens = scanner.scan()?;

    for token in tokens {
        println!("{token:?}");
    }

    Ok(())
}
