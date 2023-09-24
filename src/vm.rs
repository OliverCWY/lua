use std::collections::HashMap;
use log::debug;

pub mod byte_code;
pub mod value;
pub mod stdlib;

pub use value::Value;
pub use byte_code::ByteCode;
use stdlib::std_globals;
use crate::parse::ParseProto;

pub struct ExeState{
    globals: HashMap<String, Value>,
    stack: Vec::<Value>
}

impl ExeState {
    pub fn new() -> Self {
        ExeState {
            globals: std_globals(),
            stack: Vec::new()
        }
    }

    pub fn execute(&mut self, proto: &ParseProto) {
        for code in proto.byte_codes.iter() {
            debug!("{code:?}");
            match *code {
                ByteCode::GetGlobal(dst, name) => {
                    match proto.constants.get(name as usize) {
                        Some(Value::String(key)) => {
                            debug!("Global key: {key}");
                            let v = self.globals.get(key).expect("Invalid Global!").clone();
                            self.set_stack(dst.into(), v);
                        },
                        _ => {
                            panic!("Invalid global key!")
                        }
                    }
                },
                ByteCode::LoadConst(dst, c) => {
                    let v = proto.constants.get(c as usize).expect("Invalid Constant!").clone();
                    self.set_stack(dst.into(), v);
                },
                ByteCode::LoadBool(dst, value) => {
                    self.set_stack(dst, Value::Bool(value));
                },
                ByteCode::LoadInt(dst, value) => {
                    self.set_stack(dst, Value::Int(value as i64));
                },
                ByteCode::LoadNil(dst) => {
                    self.set_stack(dst, Value::Nil)
                },
                ByteCode::Call(func, arg) => {
                    let func = self.get_stack(func);
                    let _arg = self.get_stack(arg);
                    match func {
                        Value::Func(f) => {
                            f(self);
                        },
                        _ => panic!("Invalid call to non-function: {func:?}!")
                    }
                }
            }
        }
    }

    fn set_stack(&mut self, dst: u8, value: Value) {
        let dst = dst as usize;
        while self.stack.len() < dst+1 {
            self.stack.push(Value::Nil);
        }
        self.stack[dst] = value;
    }

    fn get_stack(&self, pos: u8) -> &Value {
        self.stack.get(pos as usize).expect("Invalid Function!")
    }

}