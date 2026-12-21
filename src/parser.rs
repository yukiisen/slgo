use std::collections::HashMap;

use crate::scanner::TokenType;
use crate::{ast::*, scanner::Token};
use crate::bufreader::BufferReader;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Expected {expected:?}, found {found:?} ({line}:{column})")]
    ExpectedToken {
        expected: TokenType,
        found: TokenType,
        line: usize,
        column: usize,
    },
    #[error("Unexpected end of file, expected {expected:?} ({line}:{column})")]
    UnexpectedEof {
        expected: TokenType,
        line: usize,
        column: usize,
    },
    #[error("Expected identifier ({line}:{column})")]
    ExpectedIdentifier {
        line: usize,
        column: usize,
    },
    #[error("Expected literal ({line}:{column})")]
    ExpectedLiteral {
        line: usize,
        column: usize,
    },
    #[error("Duplicate constant '{name}' ({line}:{column})")]
    DuplicateConstant {
        name: String,
        line: usize,
        column: usize,
    },
    #[error("Duplicate variable '{name}' ({line}:{column})")]
    DuplicateVariable {
        name: String,
        line: usize,
        column: usize,
    },
    #[error("Cannot assign to constant '{name}' ({line}:{column})")]
    ConstantReassignment {
        name: String,
        line: usize,
        column: usize,
    },
    #[error("Undefined identifier '{name}' ({line}:{column})")]
    UndefinedIdentifier {
        name: String,
        line: usize,
        column: usize,
    },
    #[error("Type mismatch: expected {expected}, found {found} ({line}:{column})")]
    TypeMismatch {
        expected: String,
        found: String,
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

    // fn next(&mut self, t: TokenType) -> Result<&Token> {
    //
    // }
}
