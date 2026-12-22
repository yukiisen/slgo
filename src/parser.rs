use std::collections::HashMap;
use std::ops::RangeInclusive;

use crate::scanner::{Literal, TokenType};
use crate::{ast::*, scanner::Token};
use crate::bufreader::BufferReader;
use thiserror::Error;

macro_rules! binary_expr {
    ($name:ident, $next:ident, $($op:pat_param)|+) => {
        fn $name(&mut self) -> Result<Expr> {
            let mut lhs = self.$next()?;

            while matches!(self.peek_token()?.kind, $($op)|+) {
                let op = self.peek_token()?.kind;
                self.tokens.read();

                let rhs = self.$next()?;

                lhs = Expr::Binary {
                    lhs: Box::new(lhs),
                    op,
                    rhs: Box::new(rhs),
                };
            }

            Ok(lhs)
        }
    };
}

type Result<T> = std::result::Result<T, ParserError>;

pub struct Parser<'a> {
    tokens: BufferReader<'a, Token>,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self { tokens: BufferReader::new(tokens) }
    }

    pub fn parse(&mut self) -> Result<Program> {
        let mut program = Program {
            name: self.title()?,
            constants: self.constants()?,
            variables: self.variables()?,
            instructions: Vec::new(),
        };

        Ok(program)
    }

    // subsections
    fn constant(&mut self) -> Result<Option<(String, Value)>> {
        let Ok(ident) = self.identifier() else { return Ok(None) };
        self.match_token(TokenType::Assign)?;
        let Some(literal) = &self.literal()?.value else {
            unreachable!("self.literal() guarantees that value will be present")
        };

        Ok(Some((ident, literal.into())))
    }

    fn variable(&mut self) -> Result<Option<(Vec<String>, TokenType)>> {
        let mut idents = Vec::new();

        let Ok(id) = self.identifier() else { return Ok(None); };
        idents.push(id);

        loop {
            if self.match_token(TokenType::Comma).is_err() { break; }
            idents.push(self.identifier()?);
        }

        self.match_token(TokenType::Colon)?;
        let token = self.vtype()?;

        Ok(Some((idents, token.kind)))
    }

    // sections
    fn constants(&mut self) -> Result<HashMap<String, Value>> {
        let mut out = HashMap::new();

        if self.match_token(TokenType::Constants).is_err() { return Ok(out); }

        while let Some((ident, value)) = self.constant()? {
            out.insert(ident, value);
        }

        Ok(out)
    }

    fn variables(&mut self) -> Result<HashMap<String, Value>> {
        let mut out = HashMap::new();

        if self.match_token(TokenType::Variables).is_err() { return Ok(out); }

        while let Some((idents, v_type)) = self.variable()? {
            for ident in idents {
                match v_type {
                    TokenType::Integer => out.insert(ident, Value::Int(0)),
                    TokenType::Real => out.insert(ident, Value::Float(0.0)),
                    TokenType::Boolean => out.insert(ident, Value::Bool(false)),
                    _ => unreachable!("self.variable() should return only types"),
                };
            }
        }

        Ok(out)
    }

    fn title(&mut self) -> Result<String> {
        self.match_token(TokenType::Algorithm)?;
        self.identifier()
    }

    // token handlers
    fn identifier(&mut self) -> Result<String> {
        let ident = self.match_token(TokenType::Identifier)?;
        let Some(Literal::Identifier(ident)) = &ident.value else { unreachable!("Identifier token must have an identifier value"); };
        Ok(ident.clone())
    }

    fn literal(&mut self) -> Result<&Token> {
        let Some(next) = self.tokens.read() else {
            unreachable!("EOF token should always exist");
        };

        match next.kind {
            TokenType::String | TokenType::Float | TokenType::Int | TokenType::Boolean => Ok(next),
            _ => Err(ParserError::ExpectedLiteral { line: next.line, column: next.column }),
        }
    }


    fn primary(&mut self) -> Result<Expr> {
        let token = self.peek_token()?;

        match token.kind {
            TokenType::String | TokenType::Float | TokenType::Int | TokenType::Boolean => {
                let Some(value) = &token.value else { unreachable!("Literal tokens should always have a value") };
                let value: Value = value.into();
                self.tokens.read(); // consume the literal
                
                Ok(Expr::Literal(Reference::Static(value)))
            }
            TokenType::Identifier => {
                let ident = self.identifier()?;
                Ok(Expr::Literal(Reference::Dynamic(ident)))
            }
            TokenType::LeftParen => {
                self.tokens.read();
                let expr = self.expr()?;
                self.match_token(TokenType::RightParen)?;
                Ok(Expr::Grouping(Box::new(expr)))
            }
            _ => Err(ParserError::ExpectedExpr { line: token.line, column: token.column })
        }
    }

    fn neg(&mut self) -> Result<Expr> {
        let token = self.peek_token()?;

        if token.kind == TokenType::Sub {
            self.tokens.read();
            Ok(Expr::Unary { op: UnaryOp::Neg, rhs: Box::new(self.neg()?) })
        } else {
            self.primary()
        }
    }

    fn not(&mut self) -> Result<Expr> {
        let token = self.peek_token()?;

        if token.kind == TokenType::Not {
            self.tokens.read();
            Ok(Expr::Unary { op: UnaryOp::Not, rhs: Box::new(self.not()?) })
        } else {
            self.equality()
        }
    }

    binary_expr!(factor, neg, TokenType::Mul | TokenType::Mod | TokenType::IntDiv | TokenType::Div);
    binary_expr!(term, factor, TokenType::Add | TokenType::Sub);

    binary_expr!(comparison, term,
        TokenType::Greater | TokenType::Less |
        TokenType::GreaterEql | TokenType::LessEql
    );

    binary_expr!(equality, comparison,
        TokenType::Eql | TokenType::NotEql
    );

    binary_expr!(and, not, TokenType::And);
    binary_expr!(or, and, TokenType::Or);

    fn expr(&mut self) -> Result<Expr> {
        self.or()
    }

    fn vtype(&mut self) -> Result<&Token> {
        let Some(next) = self.tokens.read() else {
            unreachable!("EOF token should always exist");
        };

        match next.kind {
            TokenType::Real | TokenType::Integer | TokenType::Boolean => Ok(next),
            _ => Err(ParserError::ExpectedType { line: next.line, column: next.column }),
        }
    }

    // helpers
    fn match_token(&mut self, t: TokenType) -> Result<&Token> {
        let Some(next) = self.tokens.peek() else {
            unreachable!("EOF token should always exist");
        };

        if next.kind == t {
            let Some(next) = self.tokens.read() else {
                unreachable!("EOF token should always exist");
            };

            return Ok(next)
        }

        if next.kind == TokenType::Eof {
            Err(ParserError::UnexpectedEof { expected: t, line: next.line, column: next.column })
        } else {
            Err(ParserError::ExpectedToken { expected: t, found: next.kind, line: next.line, column: next.column })
        }
    }

    fn peek_token(&self) -> Result<&Token> {
        let Some(next) = self.tokens.peek() else {
            unreachable!("EOF token should always exist");
        };

        if next.kind == TokenType::Eof {
            Err(ParserError::UnexpectedEof { expected: TokenType::Instuction, line: next.line, column: next.column })
        } else {
            Ok(next)
        }
    }
}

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
    #[error("Expected type ({line}:{column})")]
    ExpectedType {
        line: usize,
        column: usize,
    },
    #[error("Expected expression ({line}:{column})")]
    ExpectedExpr {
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
