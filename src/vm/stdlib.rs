use std::collections::HashMap;

use super::ExeState;
use super::Value;

fn print(state: &mut ExeState) -> i32 {
    println!("{}", state.stack[1]);
    0
}

pub fn std_globals() -> HashMap<String, Value> {
    let mut map = HashMap::new();
    map.insert(String::from("print"), Value::Func(print));
    map
}