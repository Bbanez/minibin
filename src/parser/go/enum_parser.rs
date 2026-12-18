use crate::parser::main::ParserOutputItem;
use crate::schema::typ::Schema;
use crate::string_templates::{
    go_enum::go_enum, go_enum_from_str_case::go_enum_from_str_case,
    go_enum_to_str_case::go_enum_to_str_case, go_enum_value::go_enum_value,
    go_enum_value_list_item::go_enum_value_list_item,
};
use crate::utils::string::to_upper_snake_case;

pub fn parse_enum(sch: &mut Schema) -> ParserOutputItem {
    let name = &sch.pascal_name;
    let upper_name = to_upper_snake_case(name);
    let mut longest_name_len = 1;

    for enum_item in &mut sch.enums {
        enum_item.go_name = format!("{}_{}", upper_name, to_upper_snake_case(&enum_item.name));
        longest_name_len = longest_name_len.max(enum_item.go_name.len());
    }

    let mut from_str_cases = Vec::new();
    let mut to_str_cases = Vec::new();
    let mut value_list = Vec::new();
    let mut values = Vec::new();

    for enum_item in &sch.enums {
        let value = enum_item.value.as_deref().unwrap_or(&enum_item.name);
        let indent = " ".repeat(longest_name_len - enum_item.go_name.len() + 1);
        from_str_cases.push(go_enum_from_str_case(&enum_item.go_name, value));
        to_str_cases.push(go_enum_to_str_case(&enum_item.go_name, value));
        value_list.push(go_enum_value_list_item(value));
        values.push(go_enum_value(&indent, &enum_item.go_name, name, value));
    }

    ParserOutputItem {
        path: format!("enum_{}.go", sch.r_path.replace(['.', '/'], "_")),
        content: go_enum(
            &from_str_cases.join("\n"),
            name,
            &to_str_cases.join("\n"),
            &value_list.join("\n"),
            &values.join("\n"),
        ),
    }
}
