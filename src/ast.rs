use std::collections::HashMap;

use crate::scanner::{Literal, Token, TokenType};

#[derive(Debug)]
pub struct Program {
    pub name: String,
    pub constants: HashMap<String, Value>,
    pub variables: HashMap<String, Value>,
    pub instructions: Vec<Instruction>,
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
        lhs: Box<Expr>,
        op: TokenType,
        rhs: Box<Expr>
    },
    Grouping(Box<Expr>),
    Literal(Reference),
    Unary {
        op: UnaryOp,
        rhs: Box<Expr>
    }
}

#[derive(Debug)]
pub struct Case {
    pub cond: Expr,
    pub instructions: Vec<Instruction>,
}

#[derive(Debug)]
pub enum Instruction {
    Write(Vec<Expr>),
    Read(Vec<String>),
    Assign {
        lhs: String,
        rhs: Expr,
    },
    Condition(Vec<Case>),
    While {
        cond: Expr,
        instructions: Vec<Instruction>,
    }
}
