#![allow(unused)]
mod utils;
mod scanner;
mod bufreader;

use std::env;
use std::fs;
use std::error::Error;
use std::time::Duration;
use thiserror;

use crate::scanner::Scanner;
use crate::scanner::TokenType;

fn main() -> utils::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Error: No input file");
        return Ok(());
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
