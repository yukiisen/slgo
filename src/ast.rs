use std::{collections::HashMap, ffi::IntoStringError};

use crate::scanner::{Literal, Token, TokenType};

#[derive(Debug, Clone)]
pub struct Spanned<T> {
    pub value: T,
    pub line: usize,
    pub column: usize,
}

impl PartialEq<Spanned<String>> for Spanned<String> {
    fn eq(&self, other: &Spanned<String>) -> bool {
        self.value == other.value
    }
}

#[derive(Debug)]
pub struct Program {
    pub name: String,
    pub constants: HashMap<String, Value>,
    pub variables: HashMap<String, Value>,
    pub instructions: Vec<Spanned<Instruction>>,
}

#[derive(Debug)]
pub enum Value {
    String(String), 
    Float(f64), 
    Int(i64), 
    Bool(bool),
}

impl From<&Literal> for Value {
    fn from(value: &Literal) -> Self {
        match &value {
            Literal::String(val) => Value::String(val.clone()),
            Literal::Float(val) => Value::Float(*val),
            Literal::Int(val) => Value::Int(*val),
            Literal::Bool(val) => Value::Bool(*val),
            _ => unreachable!("can't convert Identifier to a value"),
        }
    }
}

#[derive(Debug)]
pub enum Reference {
    Static(Value),
    Dynamic(String),
}

#[derive(Debug)]
pub enum UnaryOp {
    Neg, Not
}

#[derive(Debug)]
pub enum Expr {
    Binary {
        lhs: Box<Spanned<Expr>>,
        op: TokenType,
        rhs: Box<Spanned<Expr>>
    },
    Grouping(Box<Spanned<Expr>>),
    Literal(Reference),
    Unary {
        op: UnaryOp,
        rhs: Box<Spanned<Expr>>
    }
}

#[derive(Debug)]
pub struct Case {
    pub cond: Spanned<Expr>,
    pub instructions: Vec<Spanned<Instruction>>,
}

#[derive(Debug)]
pub enum Instruction {
    Write(Vec<Spanned<Expr>>),
    Read(Vec<Spanned<String>>),
    Assign {
        lhs: Spanned<String>,
        rhs: Spanned<Expr>,
    },
    Condition(Vec<Case>),
    While {
        cond: Spanned<Expr>,
        instructions: Vec<Spanned<Instruction>>,
    }
}
