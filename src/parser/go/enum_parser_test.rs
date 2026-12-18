use super::enum_parser::parse_enum;
use crate::schema::typ::{Schema, SchemaEnum};

fn schema(name: &str, path: &str, enums: Vec<SchemaEnum>) -> Schema {
    Schema {
        r_path: path.to_string(),
        name: name.to_string(),
        pascal_name: name.to_string(),
        typ: "enum".to_string(),
        props: vec![],
        enums,
    }
}

fn enum_item(name: &str, value: Option<&str>) -> SchemaEnum {
    SchemaEnum {
        name: name.to_string(),
        go_name: "previous name".to_string(),
        value: value.map(str::to_string),
    }
}

#[test]
fn generates_enum_and_updates_names() {
    let mut schema = schema(
        "OrderStatus",
        "orders/status.v1-old",
        vec![
            enum_item("inProgress", Some("in-progress")),
            enum_item("DONE", None),
            enum_item("emptyValue", Some("")),
        ],
    );
    let output = parse_enum(&mut schema);

    assert_eq!(output.path, "enum_orders_status_v1-old.go");
    assert_eq!(
        schema
            .enums
            .iter()
            .map(|item| item.go_name.as_str())
            .collect::<Vec<_>>(),
        [
            "ORDER_STATUS_IN_PROGRESS",
            "ORDER_STATUS_DONE",
            "ORDER_STATUS_EMPTY_VALUE"
        ]
    );
    assert_eq!(
        output.content,
        r#"package minibin

import "fmt"

type OrderStatus string

const (
    ORDER_STATUS_IN_PROGRESS OrderStatus = "in-progress"
    ORDER_STATUS_DONE        OrderStatus = "DONE"
    ORDER_STATUS_EMPTY_VALUE OrderStatus = ""
)

var OrderStatusValues = []OrderStatus{
    "in-progress",
    "DONE",
    "",
}

func (o OrderStatus) ToStr() string {
    switch o {
    case ORDER_STATUS_IN_PROGRESS:
        return "in-progress"
    case ORDER_STATUS_DONE:
        return "DONE"
    case ORDER_STATUS_EMPTY_VALUE:
        return ""
    default:
        panic(fmt.Errorf("Invalid Lifecycle: %s", o))
    }
}

func OrderStatusFromStr(v string) (OrderStatus, error) {
    switch v {
    case "in-progress":
        return ORDER_STATUS_IN_PROGRESS, nil
    case "DONE":
        return ORDER_STATUS_DONE, nil
    case "":
        return ORDER_STATUS_EMPTY_VALUE, nil
    default:
        return "", fmt.Errorf("Invalid Lifecycle: %s", v)
    }
}"#
    );
}

#[test]
fn handles_empty_enum_and_separator_normalization() {
    let mut empty = schema("Empty", "", vec![]);
    let output = parse_enum(&mut empty);
    assert_eq!(output.path, "enum_.go");
    assert!(output.content.contains("const (\n\n)"));
    assert!(output.content.contains("var EmptyValues = []Empty{\n\n}"));

    let mut schema = schema(
        "API2Mode",
        "api",
        vec![enum_item("--hello   world__", None)],
    );
    parse_enum(&mut schema);
    // Go's ReplaceAll collapses each pair of underscores once, not repeatedly.
    assert_eq!(schema.enums[0].go_name, "API2_MODE_HELLO__WORLD");
}
