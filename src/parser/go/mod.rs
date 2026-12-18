use crate::{
    parser::main::ParserOutputItem,
    schema::{openapi::open_api_schemas, typ::Schema},
};

pub mod enum_parser;
pub mod object_parser;

#[cfg(test)]
mod enum_parser_test;

#[cfg(test)]
mod object_parser_test;

pub fn parse(schemas: &mut Vec<Schema>) -> Vec<ParserOutputItem> {
    let openapi_schemas = open_api_schemas();
    for schema in openapi_schemas {
        schemas.push(schema);
    }
    let mut output_items = Vec::new();
    for sch in schemas.iter_mut() {
        if sch.enums.len() > 0 {
            output_items.push(enum_parser::parse_enum(sch));
        } else if sch.props.len() > 0 {
            output_items.push(object_parser::parse_object(sch));
        }
    }
    output_items
}
