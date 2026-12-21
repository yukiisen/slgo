use std::collections::HashMap;

use crate::scanner::Token;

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

#[derive(Debug)]
pub enum Reference {
    Static(Value),
    Dynamic(String),
}

#[derive(Debug)]
pub enum Expr {
    Binary {
        lhs: Box<Expr>,
        op: Token,
        rhs: Box<Expr>
    },
    Grouping(Box<Expr>),
    Literal(Reference),
    Unary {
        op: Token,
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
