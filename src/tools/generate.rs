use crate::{parser, schema, utils};

pub fn generate(args: &utils::args::Args) {
    let mut schemas = schema::main::read(args.input.clone());
    let output: Vec<parser::main::ParserOutputItem>;
    if args.lang == "go" {
        output = parser::go::parse(&mut schemas);
    } else {
        panic!("Unsupported language: {}", args.lang);
    }
    let fs = utils::fs::FS::new(Some(args.output.clone()));
    for item in output {
        println!("Generating file: {}", item.path);
        fs.write(item.content.as_bytes(), &[&item.path]).unwrap();
    }
}
