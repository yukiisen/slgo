use std::collections::HashMap;

use crate::analyzer::analyze_program;
use crate::ast::*;
use crate::bufreader::BufferReader;
use crate::scanner::{Literal, Token, TokenType};
use thiserror::Error;

macro_rules! binary_expr {
    ($name:ident, $next:ident, $($op:pat_param)|+) => {
        fn $name(&mut self) -> Result<Spanned<Expr>> {
            let mut lhs = self.$next()?;

            let column = lhs.column;
            let line = lhs.line;

            while matches!(self.peek_token()?.kind, $($op)|+) {
                let op = self.peek_token()?.kind;
                self.tokens.read();

                let rhs = self.$next()?;

                lhs = Spanned {
                    value: Expr::Binary {
                        lhs: Box::new(lhs),
                        op,
                        rhs: Box::new(rhs),
                    },
                    line, column
                };
            }

            Ok(lhs)
        }
    };
}

type Result<T> = std::result::Result<T, ParserError>;

pub struct Parser<'a> {
    tokens: BufferReader<'a, Token>,
    used: Vec<Spanned<String>>,
    end_decl: bool,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self {
        Self {
            tokens: BufferReader::new(tokens),
            used: Vec::new(),
            end_decl: false,
        }
    }

    pub fn parse(mut self) -> Result<Program> {
        let program = Program {
            name: self.title()?,
            constants: self.constants()?,
            variables: self.variables()?,
            instructions: self.instructions()?,
        };

        self.match_token(TokenType::Eof)?;

        analyze_program(&program)?;

        Ok(program)
    }

    // sections
    fn title(&mut self) -> Result<String> {
        self.match_token(TokenType::Algorithm)?;
        Ok(self.identifier()?.value)
    }

    fn constants(&mut self) -> Result<HashMap<String, Value>> {
        let mut out = HashMap::new();

        if self.match_token(TokenType::Constants).is_err() {
            return Ok(out);
        }

        while let Some((ident, value)) = self.constant()? {
            out.insert(ident, value);
        }

        Ok(out)
    }

    fn variables(&mut self) -> Result<HashMap<String, Value>> {
        let mut out = HashMap::new();

        if self.match_token(TokenType::Variables).is_err() {
            return Ok(out);
        }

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

    fn instructions(&mut self) -> Result<Vec<Spanned<Instruction>>> {
        let mut out = Vec::new();

        self.match_token(TokenType::Begin)?;
        self.end_decl = true;

        while self.match_token(TokenType::End).is_err() {
            out.push(self.instruction()?);
        }

        Ok(out)
    }

    // subsections
    fn constant(&mut self) -> Result<Option<(String, Value)>> {
        let Ok(ident) = self.identifier() else {
            return Ok(None);
        };
        self.check_dup_decl(&ident)?;

        self.match_token(TokenType::Assign)?;

        let Some(literal) = &self.literal()?.value else {
            unreachable!("self.literal() guarantees that value will be present")
        };

        Ok(Some((ident.value, literal.into())))
    }

    fn variable(&mut self) -> Result<Option<(Vec<String>, TokenType)>> {
        let mut idents = Vec::new();

        let Ok(id) = self.identifier() else {
            return Ok(None);
        };
        self.check_dup_decl(&id)?;
        idents.push(id.value);

        loop {
            if self.match_token(TokenType::Comma).is_err() {
                break;
            }
            let id = self.identifier()?;
            self.check_dup_decl(&id)?;
            idents.push(id.value);
        }

        self.match_token(TokenType::Colon)?;
        let token = self.vtype()?;

        Ok(Some((idents, token.kind)))
    }

    fn check_dup_decl(&mut self, ident: &Spanned<String>) -> Result<()> {
        if let Some(first) = self.used.iter().find(|e| e.value == ident.value) {
            Err(ParserError::DuplicateDeclaration {
                name: ident.value.clone(),
                first_line: first.line,
                first_column: first.column,
                second_line: ident.line,
                second_column: ident.column,
            })
        } else {
            self.used.push(ident.clone());
            Ok(())
        }
    }

    fn instruction(&mut self) -> Result<Spanned<Instruction>> {
        let inst = self.peek_token()?;

        let instruction = match inst.kind {
            TokenType::Identifier => self.assignment()?,
            TokenType::If => self.condition()?,
            TokenType::While => self.while_loop()?,
            TokenType::Read => self.read()?,
            TokenType::Write => self.write()?,
            _ => {
                return Err(ParserError::ExpectedInstruction {
                    line: inst.line,
                    column: inst.column,
                });
            }
        };

        Ok(instruction)
    }

    fn assignment(&mut self) -> Result<Spanned<Instruction>> {
        let ident = self.identifier()?;
        self.match_token(TokenType::Assign)?;
        let expr = self.expr()?;

        Ok(Spanned {
            column: ident.column,
            line: ident.line,
            value: Instruction::Assign {
                lhs: ident,
                rhs: expr,
            },
        })
    }

    fn condition(&mut self) -> Result<Spanned<Instruction>> {
        let mut cases = Vec::new();

        let &Token { line, column, .. } = self.tokens.peek().unwrap(); // guaranteed from the parent
        // call

        while matches!(self.peek_token()?.kind, TokenType::If | TokenType::ElseIf) {
            self.tokens.read(); // consume if/elseif
            let cond = self.expr()?;
            self.match_token(TokenType::Then)?;

            let mut instructions = Vec::new();
            while !matches!(
                self.peek_token()?.kind,
                TokenType::ElseIf | TokenType::Else | TokenType::EndIf
            ) {
                instructions.push(self.instruction()?);
            }

            cases.push(Case { cond, instructions });
        }

        if self.peek_token()?.kind == TokenType::Else {
            let &Token { line, column, .. } = self.tokens.read().unwrap(); // consume else

            let cond = Spanned {
                value: Expr::Literal(Reference::Static(Value::Bool(true))),
                column,
                line,
            };

            let mut instructions = Vec::new();
            while self.peek_token()?.kind != TokenType::EndIf {
                instructions.push(self.instruction()?);
            }

            cases.push(Case { cond, instructions });
        }

        self.match_token(TokenType::EndIf)?;

        Ok(Spanned {
            value: Instruction::Condition(cases),
            line,
            column,
        })
    }

    fn while_loop(&mut self) -> Result<Spanned<Instruction>> {
        let &Token { line, column, .. } = self.match_token(TokenType::While)?;
        let cond = self.expr()?;
        self.match_token(TokenType::Do)?;

        let mut instructions = Vec::new();
        while self.peek_token()?.kind != TokenType::EndWhile {
            instructions.push(self.instruction()?);
        }

        self.match_token(TokenType::EndWhile)?;

        Ok(Spanned {
            value: Instruction::While { cond, instructions },
            line,
            column,
        })
    }

    fn read(&mut self) -> Result<Spanned<Instruction>> {
        let &Token { line, column, .. } = self.match_token(TokenType::Read)?;
        self.match_token(TokenType::LeftParen)?;

        let args = self.var_list()?;

        self.match_token(TokenType::RightParen)?;

        Ok(Spanned {
            value: Instruction::Read(args),
            line,
            column,
        })
    }

    fn write(&mut self) -> Result<Spanned<Instruction>> {
        let &Token { line, column, .. } = self.match_token(TokenType::Write)?;
        self.match_token(TokenType::LeftParen)?;

        let mut args = Vec::new();

        let id = self.expr()?;
        args.push(id);

        loop {
            if self.match_token(TokenType::Comma).is_err() {
                break;
            }
            args.push(self.expr()?);
        }

        self.match_token(TokenType::RightParen)?;

        Ok(Spanned {
            value: Instruction::Write(args),
            line,
            column,
        })
    }

    // token handlers
    fn identifier(&mut self) -> Result<Spanned<String>> {
        let ident = self.match_token(TokenType::Identifier)?;
        let line = ident.line;
        let column = ident.column;

        let Some(Literal::Identifier(ident)) = &ident.value else {
            unreachable!("Identifier token must have an identifier value");
        };
        let clone = Spanned {
            value: ident.clone(),
            line,
            column,
        };

        if self.end_decl && !self.used.contains(&clone) {
            Err(ParserError::UndefinedIdentifier {
                name: clone.value,
                line,
                column,
            })
        } else {
            Ok(clone)
        }
    }

    fn var_list(&mut self) -> Result<Vec<Spanned<String>>> {
        let mut idents = Vec::new();

        let id = self.identifier()?;
        idents.push(id);

        loop {
            if self.match_token(TokenType::Comma).is_err() {
                break;
            }
            idents.push(self.identifier()?);
        }

        Ok(idents)
    }

    fn literal(&mut self) -> Result<&Token> {
        let Some(next) = self.tokens.read() else {
            unreachable!("EOF token should always exist");
        };

        match next.kind {
            TokenType::String | TokenType::Float | TokenType::Int | TokenType::Bool => Ok(next),
            _ => Err(ParserError::ExpectedLiteral {
                found: next.kind,
                line: next.line,
                column: next.column,
            }),
        }
    }

    fn primary(&mut self) -> Result<Spanned<Expr>> {
        let token = self.peek_token()?;
        let line = token.line;
        let column = token.column;

        match token.kind {
            TokenType::String | TokenType::Float | TokenType::Int | TokenType::Bool => {
                let Some(value) = &token.value else {
                    unreachable!("Literal tokens should always have a value")
                };
                let value: Value = value.into();
                self.tokens.read(); // consume the literal

                Ok(Spanned {
                    value: Expr::Literal(Reference::Static(value)),
                    line,
                    column,
                })
            }
            TokenType::Identifier => {
                let ident = self.identifier()?.value;
                Ok(Spanned {
                    value: Expr::Literal(Reference::Dynamic(ident)),
                    line,
                    column,
                })
            }
            TokenType::LeftParen => {
                self.tokens.read();
                let expr = self.expr()?;
                self.match_token(TokenType::RightParen)?;
                Ok(Spanned {
                    value: Expr::Grouping(Box::new(expr)),
                    line,
                    column,
                })
            }
            _ => Err(ParserError::ExpectedExpr {
                line: token.line,
                column: token.column,
            }),
        }
    }

    fn neg(&mut self) -> Result<Spanned<Expr>> {
        let token = self.peek_token()?;

        if token.kind == TokenType::Sub {
            let &Token { line, column, .. } = self.tokens.read().unwrap();
            Ok(Spanned {
                value: Expr::Unary {
                    op: UnaryOp::Neg,
                    rhs: Box::new(self.neg()?),
                },
                line,
                column,
            })
        } else {
            self.primary()
        }
    }

    fn not(&mut self) -> Result<Spanned<Expr>> {
        let token = self.peek_token()?;

        if token.kind == TokenType::Not {
            let &Token { line, column, .. } = self.tokens.read().unwrap();
            Ok(Spanned {
                value: Expr::Unary {
                    op: UnaryOp::Not,
                    rhs: Box::new(self.not()?),
                },
                line,
                column,
            })
        } else {
            self.equality()
        }
    }

    binary_expr!(
        factor,
        neg,
        TokenType::Mul | TokenType::Mod | TokenType::IntDiv | TokenType::Div
    );
    binary_expr!(term, factor, TokenType::Add | TokenType::Sub);

    binary_expr!(
        comparison,
        term,
        TokenType::Greater | TokenType::Less | TokenType::GreaterEql | TokenType::LessEql
    );

    binary_expr!(equality, comparison, TokenType::Eql | TokenType::NotEql);

    binary_expr!(and, not, TokenType::And);
    binary_expr!(or, and, TokenType::Or);

    fn expr(&mut self) -> Result<Spanned<Expr>> {
        self.or()
    }

    fn vtype(&mut self) -> Result<&Token> {
        let Some(next) = self.tokens.read() else {
            unreachable!("EOF token should always exist");
        };

        match next.kind {
            TokenType::Real | TokenType::Integer | TokenType::Boolean => Ok(next),
            _ => Err(ParserError::ExpectedType {
                line: next.line,
                column: next.column,
            }),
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

            return Ok(next);
        }

        if next.kind == TokenType::Eof {
            Err(ParserError::UnexpectedEof {
                expected: t,
                line: next.line,
                column: next.column,
            })
        } else {
            Err(ParserError::ExpectedToken {
                expected: t,
                found: next.kind,
                line: next.line,
                column: next.column,
            })
        }
    }

    fn peek_token(&self) -> Result<&Token> {
        let Some(next) = self.tokens.peek() else {
            unreachable!("EOF token should always exist");
        };

        if next.kind == TokenType::Eof {
            Err(ParserError::UnexpectedEof {
                expected: TokenType::Instuction,
                line: next.line,
                column: next.column,
            })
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
    ExpectedIdentifier { line: usize, column: usize },
    #[error("Expected literal, found {found:?} ({line}:{column})")]
    ExpectedLiteral {
        found: TokenType,
        line: usize,
        column: usize,
    },
    #[error("Expected type ({line}:{column})")]
    ExpectedType { line: usize, column: usize },
    #[error("Expected expression ({line}:{column})")]
    ExpectedExpr { line: usize, column: usize },
    #[error("Expected instruction ({line}:{column})")]
    ExpectedInstruction { line: usize, column: usize },
    #[error("Duplicate declaration '{name}' ({second_line}:{second_column})")]
    DuplicateDeclaration {
        name: String,
        first_line: usize,
        first_column: usize,
        second_line: usize,
        second_column: usize,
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
    #[error("Type mismatch: expected {expected:?}, found {found:?} ({line}:{column})")]
    TypeMismatch {
        expected: TokenType,
        found: TokenType,
        line: usize,
        column: usize,
    },
}
