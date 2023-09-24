use std::env;
use std::fs::File;
use log::debug;
use lua::parse::ParseProto;
use lua::vm::ExeState;


fn main() {
    env_logger::init();
    let mut args = env::args();
    args.next();
    let file_name = match args.next() {
        None => panic!("Specify a filename!"),
        Some(file_name) => file_name
    };
    let file = File::open(file_name).unwrap();
    let proto = ParseProto::load(file);
    debug!("constants: {:?}", proto.constants);
    debug!("byte_codes: {:?}", proto.byte_codes);
    ExeState::new().execute(&proto);
}