use std::collections::HashMap;

use crate::scanner::TokenType;
use crate::{ast::*, scanner::Token};
use crate::bufreader::BufferReader;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Invalid token ({line}:{column})")]
    UnexpectedToken {
        line: usize,
        column: usize,
    },
}

type Result<T> = std::result::Result<T, ParserError>;

pub struct Parser<'a> {
    tokens: BufferReader<'a, Token>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self { tokens: BufferReader::new(tokens) }
    }

    pub fn parse(&mut self) -> Result<Program<'a>> {
        let mut program = Program {
            name: "",
            constants: HashMap::new(),
            variables: HashMap::new(),
            instructions: Vec::new(),
        };

        Ok(program)
    }
}
