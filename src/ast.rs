use std::collections::HashMap;

use crate::scanner::Token;

pub struct Program<'a> {
    pub name: &'a str,
    pub constants: HashMap<String, Value>,
    pub variables: HashMap<String, Value>,
    pub instructions: Vec<Instruction>,
}

pub enum Value {
    String(String), 
    Float(f64), 
    Int(i64), 
    Bool(bool),
}

pub enum Reference {
    Static(Value),
    Dynamic(String),
}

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

pub struct Case {
    pub cond: Expr,
    pub instructions: Vec<Instruction>,
}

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
