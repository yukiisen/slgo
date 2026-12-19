use crate::bufreader::*;
use std::num::ParseFloatError;
use std::str::FromStr;
use std::collections::HashMap;
use std::sync::LazyLock;
use thiserror::Error;

static KEYWORDS: LazyLock<HashMap<&str, TokenType>> = std::sync::LazyLock::new(|| std::collections::HashMap::from([
    ("Algorithm", TokenType::Algorithm),
    ("Real"     , TokenType::Real),
    ("Integer"  , TokenType::Integer),
    ("Boolean"  , TokenType::Boolean),
    ("Variables", TokenType::Variables),
    ("Constants", TokenType::Constants),
    ("Begin"    , TokenType::Begin),
    ("End"      , TokenType::End),
    ("Write"    , TokenType::Write),
    ("Read"     , TokenType::Read),
    ("If"       , TokenType::If),
    ("Then"     , TokenType::Then),
    ("ElseIf"   , TokenType::ElseIf),
    ("Else"     , TokenType::Else),
    ("EndIf"    , TokenType::EndIf),
    ("While"    , TokenType::While),
    ("Do"       , TokenType::Do),
    ("EndWhile" , TokenType::EndWhile),
    ("or"       , TokenType::Or),
    ("and"      , TokenType::And),
    ("not"      , TokenType::Not),
    ("div"      , TokenType::IntDiv),
    ("mod"      , TokenType::Mod),
    ("True"     , TokenType::Bool(true)),
    ("False"    , TokenType::Bool(false)),
]));


#[derive(Debug, Clone)]
pub enum TokenType {
    // one character
    Comma, Colon, 
    Eql, Greater, Less, 
    Add, Sub, Div, Mul, Mod, 
    LeftParen, RightParen,

    // two characters
    Assign, GreaterEql, LessEql, NotEql,

    // literals
    Identifier(String), String(String), Float(f64), Int(i64), Bool(bool),

    // types 
    Real, Integer, Boolean,

    // keywords
    Algorithm, Constants, Variables, 
    Begin, End, Write, Read, 
    If, Then, ElseIf, EndIf, Else, 
    While, Do, EndWhile,
    Or, And, Not, IntDiv,

    Eof,
}

impl TokenType {
    pub fn single(c: char) -> Option<Self> {
        match c {
            ',' => Some(Self::Comma),
            '=' => Some(Self::Eql),
            '+' => Some(Self::Add),
            '-' => Some(Self::Sub),
            '*' => Some(Self::Mul),
            '/' => Some(Self::Div),
            '(' => Some(Self::LeftParen),
            ')' => Some(Self::RightParen),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct Token {
    pub kind: TokenType,
    pub line: usize,
    pub column: usize
}

#[derive(Error, Debug)]
pub enum ScannerError {
    #[error("Invalid token {token:?} ({line}:{column})")]
    UnexpectedToken {
        token: char,
        line: usize,
        column: usize,
    },
    #[error("Unterminated string ({line}:{column})")]
    UnterminatedString {
        line: usize,
        column: usize,
    },
    #[error("Invalid number ({line}:{column})")]
    InvalidInteger {
        line: usize,
        column: usize,
    },
}

type Result<T> = std::result::Result<T, ScannerError>;

pub struct Scanner<'a> {
    source: BufferReader<'a, u8>,
    start: usize,
    line: usize,
    line_start: usize,
    column: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {
        Self { source: BufferReader::new(source.as_bytes()), start: 0, column: 0, line: 1, line_start: 0 }
    }

    pub fn scan(&mut self) -> Result<Vec<Token>> {
        let mut tokens = Vec::new();

        while !self.source.is_eof() {
            self.start = self.source.cursor;

            if let Some(token) = self.get_token()? {
                tokens.push(token);
            }
        }

        tokens.push(Token { kind: TokenType::Eof, line: self.line, column: self.column });
        Ok(tokens)
    }

    fn get_token(&mut self) -> Result<Option<Token>> {
        let c = self.source.read()
            .expect("get_token requires checking eof first"); // this should not panic unless something unexpected
                                                              // happens
        self.column = self.start - self.line_start + 1;
        
        match c as char {

            // one character tokens
            ',' | '=' | '+' | '-' | '*' | '(' | ')' => {
                return Ok(Some(Token { 
                    kind: TokenType::single(c as char).expect("match arm should only include safe single character tokens"), 
                    line: self.line, column: self.column 
                }))
            },

            '\n' => {
                self.line += 1;
                self.line_start = self.source.cursor;
                return Ok(None)
            }

            // two character tokens
            // comments
            '/' => {
                return if self.source.matches('/' as u8) {
                    self.source.skip_until('\n' as u8);
                    self.source.cursor -= 1;
                    Ok(None)
                } else {
                    Ok(Some(Token { 
                        kind: TokenType::single(c as char).expect("match arm should only include safe single character tokens"), 
                        line: self.line, column: self.column 
                    }))
                };
            }

            ':' => {
                return if self.source.matches('=' as u8) {
                    Ok(Some(Token { kind: TokenType::Assign, line: self.line, column: self.column }))
                } else {
                    Ok(Some(Token { kind: TokenType::Colon, line: self.line, column: self.column }))
                }
            }

            '<' => {
                return if self.source.matches('>' as u8) {
                    Ok(Some(Token { kind: TokenType::NotEql, line: self.line, column: self.column }))
                } else if self.source.matches('=' as u8) {
                    Ok(Some(Token { kind: TokenType::LessEql, line: self.line, column: self.column }))
                } else {
                    Ok(Some(Token { kind: TokenType::Less, line: self.line, column: self.column }))
                }
            }

            '>' => {
                return if self.source.matches('=' as u8) {
                    Ok(Some(Token { kind: TokenType::GreaterEql, line: self.line, column: self.column }))
                } else {
                    Ok(Some(Token { kind: TokenType::Greater, line: self.line, column: self.column }))
                }
            }

            // strings
            '"' => {
                if !self.source.skip_until('"' as u8) {
                    return Err(ScannerError::UnterminatedString { line: self.line, column: self.column });
                }

                let chars = self.source.slice_to_cursor(self.start).iter().map(|&e| e as char);
                let end = chars.len() - 2;

                let content = String::from_iter(chars.skip(1).take(end));
                
                return Ok(Some(Token { 
                    kind: TokenType::String(content), 
                    line: self.line, 
                    column: self.column 
                }))
            }

            // non effective
            ' ' | '\r' | '\t' => return Ok(None),

            _ => {}
        };

        if is_digit(c as char) {
            let mut is_float = false;

            while is_digit(self.source.peek().unwrap_or(0) as char) { self.source.read(); }

            if self.source.matches('.' as u8) {
                if !is_digit(self.source.peek().unwrap_or(0) as char) {
                    return Err(ScannerError::UnexpectedToken { token: self.source.read().unwrap_or(0) as char, line: self.line, column: self.column })
                }

                is_float = true;
                while is_digit(self.source.peek().unwrap_or(0) as char) { self.source.read(); }
            }
            
            let chars = self.source.slice_to_cursor(self.start).iter().map(|&e| e as char);
            let content = String::from_iter(chars);

            return if is_float {
                let num = f64::from_str(&content).map_err(|e| ScannerError::InvalidInteger { line: self.line, column: self.column })?;
                Ok(Some(Token { kind: TokenType::Float(num), line: self.line, column: self.column }))
            } else {
                let num = i64::from_str(&content).map_err(|e| ScannerError::InvalidInteger { line: self.line, column: self.column })?;
                Ok(Some(Token { kind: TokenType::Int(num), line: self.line, column: self.column }))
            }
        }
    
        if is_alpha(c as char) {
            while is_alpha_num(self.source.peek().unwrap_or(0) as char) { self.source.read(); }

            let chars = self.source.slice_to_cursor(self.start).iter().map(|&e| e as char);
            let content = String::from_iter(chars);

            return if let Some(keyword) = KEYWORDS.get(&content.as_str()) {
                // clone doesn't allocate in this case
                Ok(Some(Token { kind: keyword.clone(), line: self.line, column: self.column })) 
            } else {
                Ok(Some(Token { kind: TokenType::Identifier(content), line: self.line, column: self.column })) 
            }
        }

        Err(ScannerError::UnexpectedToken { token: c as char, line: self.line, column: self.column })
    }
}

fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

fn is_alpha(c: char) -> bool {
    (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c == '_')
}

fn is_alpha_num(c: char) -> bool {
    is_digit(c) || is_alpha(c)
}
