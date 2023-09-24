use std::fs::File;

mod lex;

pub use crate::vm::Value;
use std::io::{Read, Seek};

pub use crate::vm::ByteCode;
pub use lex::{Lex, Token};

fn expect(next: Token, expected: Token) {
    if next != expected {
        panic!("Expected {expected}, received {next}");
    }
}

#[derive(Debug)]
pub struct ParseProto {
    pub constants: Vec::<Value>,
    pub byte_codes: Vec::<ByteCode>
}

impl ParseProto {

    fn add_const(&mut self, v: Value) -> u8 {
        self.constants.iter().position(|x| x == &v).unwrap_or_else(|| {
            self.constants.push(v);
            self.constants.len() - 1
        }) as u8
    }

    fn add_bytecode(&mut self, byte_code: ByteCode) -> u8 {
        self.byte_codes.push(byte_code);
        self.constants.len() as u8 -1
    }

    fn load_const(&mut self, i: u8, value: Value) -> ByteCode {
        let ic = self.add_const(value);
        ByteCode::LoadConst(i, ic)
    }

    fn load_exp(&mut self, lex: &mut Lex) -> ByteCode {
        ByteCode::LoadNil(0)
    }

    pub fn new() -> ParseProto {
        ParseProto {
            constants: Vec::new(),
            byte_codes: Vec::new()
        }
    }

    pub fn load(input: File) -> ParseProto {
        let mut proto = ParseProto::new();
        let mut lex = Lex::new(input);
        loop {
            match lex.next() {
                Token::Name(name) => {
                    let ic = proto.add_const(Value::String(name));
                    proto.add_bytecode(ByteCode::GetGlobal(0, ic));
    
                    let byte_code = match lex.next() {
                        Token::ParL => {
                            let byte_code = match lex.next() {
                                Token::Nil => ByteCode::LoadNil(1),
                                Token::True => ByteCode::LoadBool(1, true),
                                Token::False => ByteCode::LoadBool(1, false),
                                Token::Int(i) => {
                                    match i16::try_from(i) {
                                        Ok(i) => ByteCode::LoadInt(1, i),
                                        Err(_) => proto.load_const(1, Value::Int(i))
                                    }
                                },
                                Token::Float(f) => proto.load_const(1, Value::Float(f)),
                                t => panic!("Unexpected token: {t}")
                            };
                            expect(&lex, Token::ParR);
                            byte_code
                        },
                        Token::String(s) => proto.load_const(1, Value::String(s)),
                        t => panic!("Unexpected token: {t}")
                    };
                    proto.add_bytecode(byte_code);
                    proto.add_bytecode(ByteCode::Call(0, 1));
                },
                Token::Local => {
                    let var = match lex.next() {
                        Token::Name(s) => s,
                        token => panic!("Unexpected token: {token}")
                    };

                    expect(lex.next(), Token::Assign);

                    let byte_code = proto.load_exp(&lex);

                    proto.add_bytecode(byte_code);

                },
                Token::EoF => break,
                t => panic!("Unexpected token: {t}")
            }
        };
        proto
    }
}