use crate::{schema, utils};

pub fn generate(args: &utils::args::Args) {
    let schemas = schema::main::read(args.input.clone());
    println!("Generating code for {:?} schemas...", schemas);
}
