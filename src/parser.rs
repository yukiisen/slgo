use crate::{ast::*, scanner::Token};
use crate::bufreader::BufferReader;


pub struct Parser<'a> {
    tokens: BufferReader<'a, Token>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self { tokens: BufferReader::new(tokens) }
    }
}
