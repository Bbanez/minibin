pub mod enum_parser;
pub mod object_parser;

#[cfg(test)]
mod object_parser_test;

use crate::{
    parser::main::ParserOutputItem, schema::typ::Schema, string_templates::ts_common::ts_common,
};

pub fn parse(schemas: &mut Vec<Schema>) -> Vec<ParserOutputItem> {
    let mut main_data = ParserOutputItem {
        path: "minibin_generated.ts".to_string(),
        content: ts_common(),
    };
    for sch in schemas.iter_mut() {
        if sch.enums.len() > 0 {
            main_data
                .content
                .push_str(&enum_parser::enum_parser(sch).content);
            main_data.content.push_str("\n\n");
        } else if sch.props.len() > 0 {
            main_data
                .content
                .push_str(&object_parser::parse_object(sch).content);
            main_data.content.push_str("\n\n");
        }
    }
    vec![main_data]
}
