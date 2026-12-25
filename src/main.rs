#![allow(unused)]
mod utils;
mod bufreader;
mod scanner;
mod ast;
mod parser;
mod analyzer;

use std::env;
use std::fs;

use scanner::Scanner;
use parser::Parser;

fn main() -> utils::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Error: No input file");
        std::process::exit(1);
    }

    let filename = &args[1];
    let content = fs::read_to_string(filename)?;
    
    let tokens = Scanner::new(&content).scan()?;
    let ast = Parser::new(&tokens).parse()?;

    println!("{ast:?}");

    Ok(())
}
