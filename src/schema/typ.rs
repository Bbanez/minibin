use serde::{Deserialize, Serialize};

pub const SCHEMA_PROP_ALLOWED_TYPES: [&str; 12] = [
    "string", "i32", "i64", "u32", "u64", "f32", "f64", "bool", "object", "enum", "bytes", "hmap",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaProp {
    #[serde(default)]
    pub desc: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub go_name: String,
    #[serde(default)]
    pub typ: String,
    #[serde(default, skip_serializing)]
    pub go_typ: String,
    pub decimals: Option<f32>,
    #[serde(rename = "ref")]
    pub ref_: Option<String>,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub array: bool,
    #[serde(rename = "bsonName")]
    pub bson_name: Option<String>,
    #[serde(rename = "jsonName")]
    pub json_name: Option<String>,
    #[serde(rename = "hmapTyp")]
    pub hmap_typ: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaEnum {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub go_name: String,
    #[serde(default)]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schema {
    #[serde(default)]
    pub r_path: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub pascal_name: String,
    #[serde(default)]
    pub typ: String,
    #[serde(default)]
    pub props: Vec<SchemaProp>,
    #[serde(default)]
    pub enums: Vec<SchemaEnum>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaHMapKeyValue<T> {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub value: T,
}
