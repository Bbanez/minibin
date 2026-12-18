pub mod math;
pub mod parser;
pub mod schema;
pub mod string_templates;
pub mod tools;
pub mod utils;

fn main() {
    let args = utils::args::get();
    if args.input.len() > 0 && args.output.len() > 0 && args.lang != "" {
        return tools::generate::generate(&args);
    } else if args.clear {
        return tools::clear::clear(&args);
    }
    utils::args::print_help();
    panic!("Invalid arguments combination provided.");
}
