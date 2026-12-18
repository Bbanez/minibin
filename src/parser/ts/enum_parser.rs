use crate::{
    parser::main::ParserOutputItem,
    schema::typ::Schema,
    string_templates::{
        ts_enum::ts_enum, ts_enum_value::ts_enum_value,
        ts_enum_value_list_item::ts_enum_value_list_item,
    },
};

pub fn enum_parser(sch: &mut Schema) -> ParserOutputItem {
    let name = &sch.pascal_name;
    let mut values = Vec::new();
    let mut list_items = Vec::new();
    let mut default_value = "".to_string();

    for i in 0..sch.enums.len() {
        let en = &sch.enums[i];
        let value: String;
        if en.value.is_some() {
            value = en.value.clone().unwrap();
        } else {
            value = en.name.clone();
        }
        if i == 0 {
            default_value = value.clone();
        }
        values.push(ts_enum_value(&value));
        list_items.push(ts_enum_value_list_item(&value));
    }

    let enum_data = ts_enum(
        default_value.as_str(),
        name,
        list_items.join("\n").as_str(),
        values.join("\n").as_str(),
    );

    ParserOutputItem {
        path: format!("enum_{}.ts", sch.r_path.replace(['.', '/'], "_")),
        content: enum_data,
    }
}
