use std::fmt;

use crate::vm::ExeState;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Func(fn (&mut ExeState) -> i32)
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), fmt::Error> {
        match self {
            Self::Nil => write!(f, "nil"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Int(i) => write!(f,"{i}"),
            Self::Float(n) => write!(f,"{n:?}"),
            Self::String(s) => write!(f, "{s}"),
            Self::Func(_) => write!(f, "function")
        }
    }
}