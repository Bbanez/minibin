use crate::{
    parser::main::ParserOutputItem,
    schema::{openapi::open_api_schemas, typ::Schema},
    string_templates::{go_common::go_common, go_openapi_common::go_openapi_common},
};

pub mod enum_parser;
pub mod object_parser;

#[cfg(test)]
mod enum_parser_test;

#[cfg(test)]
mod object_parser_test;

pub fn parse(schemas: &mut Vec<Schema>) -> Vec<ParserOutputItem> {
    schemas.extend(open_api_schemas());
    let mut output_items = vec![
        ParserOutputItem {
            path: "minibin__common.go".to_string(),
            content: go_common(),
        },
        ParserOutputItem {
            path: "minibin__openapi_utils.go".to_string(),
            content: go_openapi_common(),
        },
    ];
    for sch in schemas.iter_mut() {
        if sch.enums.len() > 0 {
            output_items.push(enum_parser::parse_enum(sch));
        } else if sch.props.len() > 0 {
            output_items.push(object_parser::parse_object(sch));
        }
    }
    output_items
}
