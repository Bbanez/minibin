use crate::schema::typ::{Schema, SchemaEnum, SchemaProp};

fn prop(name: &str, go_name: &str, typ: &str, required: bool) -> SchemaProp {
    SchemaProp {
        desc: String::new(),
        name: name.to_string(),
        go_name: go_name.to_string(),
        typ: typ.to_string(),
        go_typ: String::new(),
        decimals: None,
        ref_: None,
        required,
        array: false,
        bson_name: None,
        json_name: None,
        hmap_typ: None,
    }
}

fn object_schema(name: &str, r_path: &str, props: Vec<SchemaProp>) -> Schema {
    Schema {
        name: name.to_string(),
        pascal_name: name.to_string(),
        r_path: r_path.to_string(),
        typ: String::new(),
        props,
        enums: vec![],
    }
}

pub fn open_api_schemas() -> Vec<Schema> {
    let mut result: Vec<Schema> = vec![];
    result.push(Schema {
        r_path: "openapi_object_schema".to_string(),
        name: "OpenApiObjectSchema".to_string(),
        pascal_name: "OpenApiObjectSchema".to_string(),
        typ: "".to_string(),
        props: vec![
            SchemaProp {
                desc: "".to_string(),
                name: "format".to_string(),
                go_name: "Format".to_string(),
                typ: "string".to_string(),
                go_typ: String::new(),
                decimals: None,
                ref_: None,
                required: false,
                array: false,
                bson_name: None,
                json_name: None,
                hmap_typ: None,
            },
            SchemaProp {
                name: "typ".to_string(),
                go_name: "typ".to_string(),
                json_name: Some("type".to_string()),
                typ: "string".to_string(),
                go_typ: String::new(),
                required: false,
                array: false,
                hmap_typ: None,
                bson_name: None,
                ref_: None,
                desc: "".to_string(),
                decimals: None,
            },
            SchemaProp {
                name: "enum".to_string(),
                go_name: "Enum".to_string(),
                typ: "string".to_string(),
                go_typ: String::new(),
                required: false,
                array: true,
                hmap_typ: None,
                bson_name: None,
                ref_: None,
                desc: "".to_string(),
                decimals: None,
                json_name: None,
            },
            SchemaProp {
                name: "ref".to_string(),
                go_name: "ref_".to_string(),
                typ: "string".to_string(),
                go_typ: String::new(),
                required: false,
                array: false,
                json_name: Some("$ref".to_string()),
                hmap_typ: None,
                bson_name: None,
                ref_: None,
                desc: "".to_string(),
                decimals: None,
            },
            SchemaProp {
                name: "schema".to_string(),
                go_name: "Schema".to_string(),
                typ: "object".to_string(),
                go_typ: String::new(),
                ref_: Some(".OpenApiObjectSchema".to_string()),
                required: false,
                array: false,
                hmap_typ: None,
                bson_name: None,
                desc: "".to_string(),
                decimals: None,
                json_name: None,
            },
            SchemaProp {
                name: "required".to_string(),
                go_name: "Required".to_string(),
                typ: "string".to_string(),
                go_typ: String::new(),
                required: false,
                array: true,
                hmap_typ: None,
                bson_name: None,
                ref_: None,
                desc: "".to_string(),
                decimals: None,
                json_name: None,
            },
            SchemaProp {
                name: "properties".to_string(),
                go_name: "Properties".to_string(),
                typ: "hmap".to_string(),
                go_typ: String::new(),
                hmap_typ: Some("object".to_string()),
                ref_: Some(".OpenApiObjectSchema".to_string()),
                required: false,
                bson_name: None,
                desc: "".to_string(),
                decimals: None,
                json_name: None,
                array: false,
            },
            SchemaProp {
                name: "items".to_string(),
                go_name: "Items".to_string(),
                typ: "object".to_string(),
                go_typ: String::new(),
                ref_: Some(".OpenApiObjectSchema".to_string()),
                required: false,
                hmap_typ: None,
                bson_name: None,
                desc: "".to_string(),
                decimals: None,
                json_name: None,
                array: false,
            },
        ],
        enums: vec![],
    });

    result.push(Schema {
        name: "OpenApiRouteParamType".to_string(),
        pascal_name: "OpenApiRouteParamType".to_string(),
        r_path: "openapi_route_param_type".to_string(),
        typ: "enum".to_string(),
        props: vec![],
        enums: vec![
            SchemaEnum {
                name: "PATH".to_string(),
                value: Some("path".to_string()),
                go_name: "Path".to_string(),
            },
            SchemaEnum {
                name: "QUERY".to_string(),
                value: Some("query".to_string()),
                go_name: "Query".to_string(),
            },
            SchemaEnum {
                name: "HEADER".to_string(),
                value: Some("header".to_string()),
                go_name: "Header".to_string(),
            },
            SchemaEnum {
                name: "COOKIE".to_string(),
                value: Some("cookie".to_string()),
                go_name: "Cookie".to_string(),
            },
        ],
    });

    result.push(object_schema(
        "OpenApiRouteParam",
        "openapi_route_param",
        vec![
            SchemaProp {
                ref_: Some(".OpenApiRouteParamType".to_string()),
                ..prop("in", "In", "enum", true)
            },
            prop("name", "Name", "string", true),
            prop("description", "Description", "string", false),
            prop("required", "Required", "bool", true),
            SchemaProp {
                ref_: Some(".OpenApiObjectSchema".to_string()),
                ..prop("schema", "Schema", "object", false)
            },
        ],
    ));

    result.push(object_schema(
        "OpenApiRouteRequestBody",
        "openapi_route_request_body",
        vec![
            prop("description", "Description", "string", true),
            SchemaProp {
                hmap_typ: Some("object".to_string()),
                ref_: Some(".OpenApiObjectSchema".to_string()),
                ..prop("content", "Content", "hmap", true)
            },
        ],
    ));

    result.push(object_schema(
        "OpenApiRouteResponse",
        "openapi_route_response",
        vec![
            prop("description", "Description", "string", true),
            SchemaProp {
                hmap_typ: Some("object".to_string()),
                ref_: Some(".OpenApiObjectSchema".to_string()),
                ..prop("content", "Content", "hmap", true)
            },
        ],
    ));

    result.push(object_schema(
        "OpenApiRoute",
        "openapi_route",
        vec![
            SchemaProp {
                array: true,
                ..prop("tags", "Tags", "string", false)
            },
            prop("summary", "Summary", "string", false),
            prop("description", "Description", "string", false),
            SchemaProp {
                array: true,
                ref_: Some(".OpenApiRouteParam".to_string()),
                ..prop("parameters", "Parameters", "object", false)
            },
            SchemaProp {
                ref_: Some(".OpenApiRouteRequestBody".to_string()),
                ..prop("requestBody", "RequestBody", "object", false)
            },
            SchemaProp {
                hmap_typ: Some("object".to_string()),
                ref_: Some(".OpenApiRouteResponse".to_string()),
                ..prop("responses", "Responses", "hmap", false)
            },
        ],
    ));

    result.push(object_schema(
        "OpenApiPath",
        "openapi_path",
        vec![
            SchemaProp {
                ref_: Some(".OpenApiRoute".to_string()),
                ..prop("get", "Get", "object", false)
            },
            SchemaProp {
                ref_: Some(".OpenApiRoute".to_string()),
                ..prop("post", "Post", "object", false)
            },
            SchemaProp {
                ref_: Some(".OpenApiRoute".to_string()),
                ..prop("put", "Put", "object", false)
            },
            SchemaProp {
                ref_: Some(".OpenApiRoute".to_string()),
                ..prop("delete", "Delete", "object", false)
            },
            SchemaProp {
                ref_: Some(".OpenApiRoute".to_string()),
                ..prop("head", "Head", "object", false)
            },
        ],
    ));

    result.push(object_schema(
        "OpenApiInfoContent",
        "openapi_info_content",
        vec![
            prop("name", "Name", "string", true),
            prop("url", "URL", "string", true),
            prop("email", "Email", "string", true),
        ],
    ));

    result.push(object_schema(
        "OpenApiInfo",
        "openapi_info",
        vec![
            prop("title", "Title", "string", true),
            prop("description", "Description", "string", true),
            prop("version", "Version", "string", true),
            SchemaProp {
                ref_: Some(".OpenApiInfoContent".to_string()),
                ..prop("contact", "Contact", "object", true)
            },
        ],
    ));

    result.push(object_schema(
        "OpenApiServer",
        "openapi_server",
        vec![
            prop("url", "URL", "string", true),
            prop("description", "Description", "string", true),
        ],
    ));

    result.push(object_schema(
        "OpenApiComponents",
        "openapi_components",
        vec![
            SchemaProp {
                hmap_typ: Some("object".to_string()),
                ref_: Some(".OpenApiObjectSchema".to_string()),
                ..prop("schemas", "Schemas", "hmap", true)
            },
            SchemaProp {
                hmap_typ: Some("object".to_string()),
                ref_: Some(".OpenApiObjectSchema".to_string()),
                ..prop("securitySchemes", "SecuritySchemes", "hmap", true)
            },
        ],
    ));

    result.push(object_schema(
        "OpenApiConfig",
        "openapi_config",
        vec![
            prop("openapi", "OpenApi", "string", true),
            SchemaProp {
                ref_: Some(".OpenApiInfo".to_string()),
                ..prop("info", "Info", "object", true)
            },
            SchemaProp {
                ref_: Some(".OpenApiServer".to_string()),
                array: true,
                ..prop("servers", "Servers", "object", true)
            },
            SchemaProp {
                hmap_typ: Some("object".to_string()),
                ref_: Some(".OpenApiPath".to_string()),
                ..prop("paths", "Paths", "hmap", true)
            },
            SchemaProp {
                ref_: Some(".OpenApiComponents".to_string()),
                ..prop("components", "Components", "object", true)
            },
        ],
    ));

    result
}
