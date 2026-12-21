use std::collections::HashSet;

use crate::parser::main::ParserOutputItem;
use crate::schema::typ::{Schema, SchemaProp};
use crate::string_templates::go_struct::go_struct;
use crate::string_templates::go_struct_copy_field_obj_arr_opt::go_struct_copy_field_obj_arr_opt;
use crate::string_templates::go_struct_copy_field_opt::go_struct_copy_field_opt;
use crate::string_templates::go_struct_copy_field_prim_arr_opt::go_struct_copy_field_prim_arr_opt;
use crate::string_templates::go_struct_copy_field_prim_arr_req::go_struct_copy_field_prim_arr_req;
use crate::string_templates::go_struct_copy_field_req::go_struct_copy_field_req;
use crate::string_templates::go_struct_field::go_struct_field;
use crate::string_templates::go_struct_field_init::go_struct_field_init;
use crate::string_templates::go_struct_field_init_param::go_struct_field_init_param;
use crate::string_templates::go_struct_get_prop_name_at_pos_case::go_struct_get_prop_name_at_pos_case;
use crate::string_templates::go_struct_pack_float_arr_opt::go_struct_pack_float_arr_opt;
use crate::string_templates::go_struct_pack_float_arr_req::go_struct_pack_float_arr_req;
use crate::string_templates::go_struct_pack_float_opt::go_struct_pack_float_opt;
use crate::string_templates::go_struct_pack_float_req::go_struct_pack_float_req;
use crate::string_templates::go_struct_pack_hmap_opt::go_struct_pack_hmap_opt;
use crate::string_templates::go_struct_pack_hmap_req::go_struct_pack_hmap_req;
use crate::string_templates::go_struct_pack_prim_arr_opt::go_struct_pack_prim_arr_opt;
use crate::string_templates::go_struct_pack_prim_arr_req::go_struct_pack_prim_arr_req;
use crate::string_templates::go_struct_pack_prim_opt::go_struct_pack_prim_opt;
use crate::string_templates::go_struct_pack_prim_req::go_struct_pack_prim_req;
use crate::string_templates::go_struct_prop_get_set::go_struct_prop_get_set;
use crate::string_templates::go_struct_set_prop_at_pos_case_enum_arr::go_struct_set_prop_at_pos_case_enum_arr;
use crate::string_templates::go_struct_set_prop_at_pos_case_enum_opt::go_struct_set_prop_at_pos_case_enum_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_enum_req::go_struct_set_prop_at_pos_case_enum_req;
use crate::string_templates::go_struct_set_prop_at_pos_case_float_arr_opt::go_struct_set_prop_at_pos_case_float_arr_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_float_arr_req::go_struct_set_prop_at_pos_case_float_arr_req;
use crate::string_templates::go_struct_set_prop_at_pos_case_float_opt::go_struct_set_prop_at_pos_case_float_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_float_req::go_struct_set_prop_at_pos_case_float_req;
use crate::string_templates::go_struct_set_prop_at_pos_case_hmap_float_opt::go_struct_set_prop_at_pos_case_hmap_float_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_hmap_float_req::go_struct_set_prop_at_pos_case_hmap_float_req;
use crate::string_templates::go_struct_set_prop_at_pos_case_hmap_prim_opt::go_struct_set_prop_at_pos_case_hmap_prim_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_hmap_prim_req::go_struct_set_prop_at_pos_case_hmap_prim_req;
use crate::string_templates::go_struct_set_prop_at_pos_case_obj_arr::go_struct_set_prop_at_pos_case_obj_arr;
use crate::string_templates::go_struct_set_prop_at_pos_case_obj_opt::go_struct_set_prop_at_pos_case_obj_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_obj_req::go_struct_set_prop_at_pos_case_obj_req;
use crate::string_templates::go_struct_set_prop_at_pos_case_prim_arr_opt::go_struct_set_prop_at_pos_case_prim_arr_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_prim_arr_req::go_struct_set_prop_at_pos_case_prim_arr_req;
use crate::string_templates::go_struct_set_prop_at_pos_case_prim_opt::go_struct_set_prop_at_pos_case_prim_opt;
use crate::string_templates::go_struct_set_prop_at_pos_case_prim_req::go_struct_set_prop_at_pos_case_prim_req;
use crate::string_templates::go_to_json_bytes_opt::go_to_json_bytes_opt;
use crate::string_templates::go_to_json_bytes_req::go_to_json_bytes_req;
use crate::string_templates::go_to_json_hmap_opt::go_to_json_hmap_opt;
use crate::string_templates::go_to_json_hmap_req::go_to_json_hmap_req;
use crate::string_templates::go_to_json_obj_opt::go_to_json_obj_opt;
use crate::string_templates::go_to_json_obj_req::go_to_json_obj_req;
use crate::string_templates::go_to_json_primitive_arr::go_to_json_primitive_arr;
use crate::string_templates::go_to_json_primitive_opt::go_to_json_primitive_opt;
use crate::string_templates::go_to_json_primitive_req::go_to_json_primitive_req;

pub fn parse_object(sch: &mut Schema) -> ParserOutputItem {
    let mut longest_name_len = 1;
    let mut longest_type_len = 1;
    let mut go_names = HashSet::new();
    for (i, prop) in sch.props.iter().enumerate() {
        assert!(
            valid_go_identifier(&prop.go_name),
            "invalid Go property name {:?} in {}.props[{}]",
            prop.name,
            sch.r_path,
            i
        );
        assert!(
            valid_go_identifier(&prop.name),
            "invalid Go constructor parameter {:?} in {}.props[{}]",
            prop.name,
            sch.r_path,
            i
        );
        assert!(
            go_names.insert(&prop.go_name),
            "duplicate Go property name {:?} in {}",
            prop.go_name,
            sch.r_path
        );
        assert!(
            valid_schema_text(&prop.desc)
                && prop
                    .bson_name
                    .as_deref()
                    .is_none_or(|name| valid_schema_text(name) && !name.contains(['\\', '"'])),
            "invalid description or BSON name in {}.props[{}]",
            sch.r_path,
            i
        );
        let typ = mini_typ_to_go_typ(&prop.typ, prop.hmap_typ.as_deref(), prop.ref_.as_deref());
        longest_name_len = longest_name_len.max(prop.go_name.len());
        longest_type_len = longest_type_len.max(typ.len());
    }

    let mut copy_fn_fields = Vec::new();
    let mut get_prop_name_cases = Vec::new();
    let mut getters_setters = Vec::new();
    let mut struct_fields = Vec::new();
    let mut struct_fields_init = Vec::new();
    let mut struct_fields_init_params = Vec::new();
    let mut set_prop_cases = Vec::new();
    let mut pack_fn_body = Vec::new();
    let mut to_json_body = Vec::new();

    for (pos, prop) in sch.props.iter_mut().enumerate() {
        let pos = pos.to_string();
        let root_typ =
            mini_typ_to_go_typ(&prop.typ, prop.hmap_typ.as_deref(), prop.ref_.as_deref());
        let mut typ = root_typ.clone();
        if !prop.required || (prop.array && prop.typ == "object") {
            typ.insert(0, '*');
        }
        if prop.array && prop.hmap_typ.is_none() {
            typ.insert_str(0, "[]");
        }
        prop.go_typ.clone_from(&typ);
        let name_indent = " ".repeat(longest_name_len - prop.go_name.len() + 1);
        let type_indent = " ".repeat((longest_type_len + 1).saturating_sub(typ.len()));
        let json_name = prop.json_name.as_deref().unwrap_or(&prop.name);
        let desc = if prop.desc.is_empty() {
            String::new()
        } else {
            format!("// {}", prop.desc)
        };

        get_prop_name_cases.push(go_struct_get_prop_name_at_pos_case(&pos, &prop.name));
        getters_setters.push(go_struct_prop_get_set(
            &prop.go_name,
            &sch.pascal_name,
            &typ,
        ));
        struct_fields.push(go_struct_field(
            "`",
            &type_indent,
            &desc,
            json_name,
            &name_indent,
            "",
            &prop.go_name,
            &typ,
        ));
        struct_fields_init.push(go_struct_field_init(&name_indent, &prop.go_name));
        struct_fields_init_params.push(go_struct_field_init_param(
            &desc,
            &type_indent,
            &name_indent,
            &prop.go_name,
            &typ,
        ));
        copy_fn_fields.extend(copy_prop(prop, &root_typ, &name_indent));
        pack_fn_body.extend(pack_prop(&sch.r_path, prop, &pos));
        set_prop_cases.extend(set_prop_fn_wrapper(prop, &pos, &root_typ));
        to_json_body.push(to_json_body_wrapper(prop));
    }

    ParserOutputItem {
        path: format!("obj_{}.go", sch.r_path.replace(['.', '/', '-'], "_")),
        content: go_struct(
            &copy_fn_fields.join("\n"),
            &get_prop_name_cases.join("\n"),
            &getters_setters.join("\n\n"),
            &pack_fn_body.join("\n"),
            &set_prop_cases.join("\n"),
            &struct_fields.join("\n"),
            &struct_fields_init.join("\n"),
            &struct_fields_init_params.join("\n"),
            &sch.pascal_name,
            &to_json_body.join("\n"),
        ),
    }
}

fn pack_prim(prop: &SchemaProp, pack_fn: &str, pos: &str, method_call: &str) -> String {
    let name = &prop.go_name;
    match (prop.array, prop.required) {
        (true, true) => go_struct_pack_prim_arr_req(method_call, pack_fn, pos, name),
        (true, false) => go_struct_pack_prim_arr_opt(method_call, pack_fn, pos, name),
        (false, true) => go_struct_pack_prim_req(method_call, pack_fn, pos, name),
        (false, false) => go_struct_pack_prim_opt(method_call, pack_fn, pos, name),
    }
}

fn pack_prop(path: &str, prop: &SchemaProp, pos: &str) -> Vec<String> {
    let name = &prop.go_name;
    let value = match prop.typ.as_str() {
        "string" => pack_prim(prop, "PackString", pos, ""),
        "i32" => pack_prim(prop, "PackInt32", pos, ""),
        "i64" => pack_prim(prop, "PackInt64", pos, ""),
        "u32" => pack_prim(prop, "PackUint32", pos, ""),
        "u64" => pack_prim(prop, "PackUint64", pos, ""),
        "bool" => pack_prim(prop, "PackBool", pos, ""),
        "object" => pack_prim(prop, "PackObject", pos, ".Pack()"),
        "enum" => pack_prim(prop, "PackEnum", pos, ".ToStr()"),
        "bytes" => pack_prim(prop, "PackBytes", pos, ""),
        "f32" | "f64" => {
            let divider = prop.decimals.unwrap_or(0.0).to_string();
            let pack_fn = if prop.typ == "f32" {
                "PackFloat32"
            } else {
                "PackFloat64"
            };
            match (prop.array, prop.required) {
                (true, true) => go_struct_pack_float_arr_req(&divider, pack_fn, pos, name),
                (true, false) => go_struct_pack_float_arr_opt(&divider, pack_fn, pos, name),
                (false, true) => go_struct_pack_float_req(&divider, pack_fn, pos, name),
                (false, false) => go_struct_pack_float_opt(&divider, pack_fn, pos, name),
            }
        }
        "hmap" => {
            let divider = prop
                .decimals
                .filter(|d| *d > 1.0)
                .map(|d| format!(",{d}"))
                .unwrap_or_default();
            let hmap_typ = prop
                .hmap_typ
                .as_deref()
                .unwrap_or_else(|| panic!("Missing HMap value type found in: {path}.props[{pos}]"));
            // The Go implementation also resolves the map value type before selecting a packer.
            mini_typ_to_go_typ(hmap_typ, None, prop.ref_.as_deref());
            let (pack_fn, method_call) = match hmap_typ {
                "string" => ("PackString", ""),
                "i32" => ("PackInt32", ""),
                "i64" => ("PackInt64", ""),
                "u32" => ("PackUint32", ""),
                "u64" => ("PackUint64", ""),
                "f32" => ("PackFloat32", ""),
                "f64" => ("PackFloat64", ""),
                "bool" => ("PackBool", ""),
                "bytes" => ("PackBytes", ""),
                "object" => ("PackObject", ".Pack()"),
                "enum" => ("PackEnum", ""),
                _ => panic!("Invalid HMap value type '{hmap_typ}' found in: {path}.props[{pos}]"),
            };
            if prop.required {
                go_struct_pack_hmap_req(&divider, method_call, pack_fn, name)
            } else {
                go_struct_pack_hmap_opt(&divider, method_call, pack_fn, name)
            }
        }
        _ => return vec![],
    };
    vec![value]
}

fn set_prop_fn_wrapper(prop: &SchemaProp, pos: &str, root_typ: &str) -> Vec<String> {
    let name = &prop.go_name;
    let value = match prop.typ.as_str() {
        "string" | "i32" | "i64" | "u32" | "u64" | "bool" => match (prop.array, prop.required) {
            (true, true) => go_struct_set_prop_at_pos_case_prim_arr_req(pos, name, root_typ),
            (true, false) => go_struct_set_prop_at_pos_case_prim_arr_opt(pos, name, root_typ),
            (false, true) => go_struct_set_prop_at_pos_case_prim_req(pos, name, root_typ),
            (false, false) => go_struct_set_prop_at_pos_case_prim_opt(pos, name, root_typ),
        },
        "f32" | "f64" => {
            let divider = prop.decimals.unwrap_or(0.0).to_string();
            let (ftype, utype) = if prop.typ == "f32" {
                ("float32", "int32")
            } else {
                ("float64", "int64")
            };
            match (prop.array, prop.required) {
                (true, true) => {
                    go_struct_set_prop_at_pos_case_float_arr_req(&divider, ftype, pos, name, utype)
                }
                (true, false) => {
                    go_struct_set_prop_at_pos_case_float_arr_opt(&divider, ftype, pos, name, utype)
                }
                (false, true) => {
                    go_struct_set_prop_at_pos_case_float_req(&divider, ftype, pos, name, utype)
                }
                (false, false) => {
                    go_struct_set_prop_at_pos_case_float_opt(&divider, ftype, pos, name, utype)
                }
            }
        }
        "enum" => match (prop.array, prop.required) {
            (true, _) => go_struct_set_prop_at_pos_case_enum_arr(root_typ, pos, name),
            (false, true) => go_struct_set_prop_at_pos_case_enum_req(root_typ, pos, name),
            (false, false) => go_struct_set_prop_at_pos_case_enum_opt(root_typ, pos, name),
        },
        "object" => match (prop.array, prop.required) {
            (true, _) => go_struct_set_prop_at_pos_case_obj_arr(root_typ, pos, name),
            (false, true) => go_struct_set_prop_at_pos_case_obj_req(root_typ, pos, name),
            (false, false) => go_struct_set_prop_at_pos_case_obj_opt(root_typ, pos, name),
        },
        "hmap" => {
            let hmap_typ = prop
                .hmap_typ
                .as_deref()
                .expect("hmapTyp is nil for type hmap");
            let value_typ = mini_typ_to_go_typ(hmap_typ, None, prop.ref_.as_deref());
            match hmap_typ {
                "string" | "i32" | "i64" | "u32" | "u64" | "bool" => {
                    let unpack_fn = match hmap_typ {
                        "string" => "UnpackString",
                        "i32" => "UnpackInt32",
                        "i64" => "UnpackInt64",
                        "u32" => "UnpackUint32",
                        "u64" => "UnpackUint64",
                        _ => "UnpackBool",
                    };
                    if prop.required {
                        go_struct_set_prop_at_pos_case_hmap_prim_req(pos, name, unpack_fn)
                    } else {
                        go_struct_set_prop_at_pos_case_hmap_prim_opt(
                            pos, name, &value_typ, unpack_fn,
                        )
                    }
                }
                "f32" | "f64" => {
                    let divider = prop.decimals.unwrap_or(0.0).to_string();
                    let unpack_fn = if hmap_typ == "f32" {
                        "UnpackInt32"
                    } else {
                        "UnpackInt64"
                    };
                    if prop.required {
                        go_struct_set_prop_at_pos_case_hmap_float_req(
                            &divider, pos, name, unpack_fn,
                        )
                    } else {
                        go_struct_set_prop_at_pos_case_hmap_float_opt(
                            &divider,
                            pos,
                            name,
                            &format!("map[string]{value_typ}"),
                            unpack_fn,
                        )
                    }
                }
                _ => return vec![],
            }
        }
        _ => return vec![],
    };
    vec![value]
}

fn copy_prop(prop: &SchemaProp, root_typ: &str, indent: &str) -> Vec<String> {
    let name = &prop.go_name;
    let value = match prop.typ.as_str() {
        "string" | "i32" | "i64" | "u32" | "u64" | "f32" | "f64" | "bool" | "enum" => {
            match (prop.array, prop.required) {
                (true, true) => go_struct_copy_field_prim_arr_req(name, root_typ),
                (true, false) => go_struct_copy_field_prim_arr_opt(name, root_typ),
                (false, true) => go_struct_copy_field_req(indent, "", name),
                (false, false) => go_struct_copy_field_opt(indent, "", name),
            }
        }
        "object" => match (prop.array, prop.required) {
            (true, _) => go_struct_copy_field_obj_arr_opt(name, root_typ),
            (false, true) => go_struct_copy_field_req(&format!("{indent}*"), ".Copy()", name),
            // The Go-only GoStructCopyField template is identical to GoStructCopyFieldReq.
            (false, false) => go_struct_copy_field_req(indent, ".Copy()", name),
        },
        _ => return vec![],
    };
    vec![value]
}

fn to_json_primitive(
    prop: &SchemaProp,
    json_key: &str,
    slice_req: &str,
    slice_opt: &str,
    format_req: &str,
    format_opt: &str,
    method_call: &str,
) -> String {
    let name = &prop.go_name;
    match (prop.array, prop.required) {
        (true, true) => go_to_json_primitive_arr(name, json_key, slice_req),
        (true, false) => go_to_json_primitive_arr(name, json_key, slice_opt),
        (false, true) => go_to_json_primitive_req(format_req, name, json_key, method_call),
        (false, false) => go_to_json_primitive_opt(format_opt, name, json_key, method_call),
    }
}

fn to_json_body_wrapper(prop: &SchemaProp) -> String {
    let json_key = prop.json_name.as_deref().unwrap_or(&prop.name);
    let name = &prop.go_name;
    let (slice_req, slice_opt, format_req, format_opt, method_call) = match prop.typ.as_str() {
        "string" => (
            "quoteStrings",
            "quoteStringPointers",
            "jsonQuote",
            "jsonQuote",
            "",
        ),
        "i32" => (
            "int32SliceToStringSlice",
            "int32SliceToStringSliceRef",
            "numToStr",
            "numToStr",
            "",
        ),
        "i64" => (
            "int64SliceToStringSlice",
            "int64SliceToStringSliceRef",
            "numToStr",
            "numToStr",
            "",
        ),
        "u32" => (
            "uint32SliceToStringSlice",
            "uint32SliceToStringSliceRef",
            "numToStr",
            "numToStr",
            "",
        ),
        "u64" => (
            "uint64SliceToStringSlice",
            "uint64SliceToStringSliceRef",
            "numToStr",
            "numToStr",
            "",
        ),
        "f32" => (
            "float32SliceToStringSlice",
            "float32SliceToStringSliceRef",
            "numToStr",
            "numToStr",
            "",
        ),
        "f64" => (
            "float64SliceToStringSlice",
            "float64SliceToStringSliceRef",
            "numToStr",
            "numToStr",
            "",
        ),
        "bool" => (
            "boolSliceToStringSlice",
            "boolSliceToStringSliceRef",
            "numToStr",
            "numToStr",
            "",
        ),
        "enum" => (
            "enumSliceToStringSlice",
            "enumSliceToStringSliceRef",
            "jsonQuote",
            "jsonQuote",
            ".ToStr()",
        ),
        "object" => {
            return if prop.array {
                go_to_json_primitive_arr(name, json_key, "objSliceToStringSlice")
            } else if prop.required {
                go_to_json_obj_req(name, json_key)
            } else {
                go_to_json_obj_opt(name, json_key)
            };
        }
        "bytes" => {
            return if prop.array {
                let slice_fn = if prop.required {
                    "bytesSliceToStringSlice"
                } else {
                    "bytesSliceToStringSliceRef"
                };
                go_to_json_primitive_arr(name, json_key, slice_fn)
            } else if prop.required {
                go_to_json_bytes_req(name, json_key)
            } else {
                go_to_json_bytes_opt(name, json_key)
            };
        }
        "hmap" => {
            let (format_fn, method) = match prop
                .hmap_typ
                .as_deref()
                .expect("hmapTyp is nil for type hmap")
            {
                "string" => ("jsonQuote", ""),
                "i32" | "i64" | "u32" | "u64" | "f32" | "f64" | "bool" => ("numToStr", ""),
                "enum" => ("jsonQuote", ".ToStr()"),
                "object" => ("", ".ToJson()"),
                _ => ("", ""),
            };
            return if prop.required {
                go_to_json_hmap_req(format_fn, name, method)
            } else {
                go_to_json_hmap_opt(format_fn, name, method)
            };
        }
        _ => return format!("// Unknown type: {}", prop.typ),
    };
    to_json_primitive(
        prop,
        json_key,
        slice_req,
        slice_opt,
        format_req,
        format_opt,
        method_call,
    )
}

fn mini_typ_to_go_typ(typ: &str, hmap_typ: Option<&str>, reference: Option<&str>) -> String {
    match typ {
        "string" => "string".to_string(),
        "i32" => "int32".to_string(),
        "i64" => "int64".to_string(),
        "u32" => "uint32".to_string(),
        "u64" => "uint64".to_string(),
        "f32" => "float32".to_string(),
        "f64" => "float64".to_string(),
        "bool" => "bool".to_string(),
        "enum" | "object" => {
            if reference.is_none() {
                panic!("ref is nil for type {typ}");
            }
            go_ref_type(reference, "")
        }
        "bytes" => "[]byte".to_string(),
        "hmap" => {
            let value_typ = hmap_typ.unwrap_or_else(|| panic!("hmapTyp is nil for type {typ}"));
            let value = match value_typ {
                "string" | "i32" | "i64" | "u32" | "u64" | "f32" | "f64" | "bool" | "bytes"
                | "enum" | "object" => mini_typ_to_go_typ(value_typ, None, reference),
                _ => panic!("invalid hmapTyp: {value_typ}"),
            };
            format!("map[string]{value}")
        }
        _ => panic!("invalid miniTyp: {typ}"),
    }
}

fn valid_go_identifier(name: &str) -> bool {
    // The Go implementation validates the first byte separately from the remaining runes.
    let Some(&first) = name.as_bytes().first() else {
        return false;
    };
    if !(char::from(first).is_alphabetic() || first == b'_') || !name.is_char_boundary(1) {
        return false;
    }
    if !name[1..]
        .chars()
        .all(|c| c.is_alphabetic() || c.is_numeric() || c == '_')
    {
        return false;
    }
    !matches!(
        name,
        "break"
            | "default"
            | "func"
            | "interface"
            | "select"
            | "case"
            | "defer"
            | "go"
            | "map"
            | "struct"
            | "chan"
            | "else"
            | "goto"
            | "package"
            | "switch"
            | "const"
            | "fallthrough"
            | "if"
            | "range"
            | "type"
            | "continue"
            | "for"
            | "import"
            | "return"
            | "var"
    )
}

fn valid_schema_text(value: &str) -> bool {
    !value.contains(['\r', '\n', '`'])
}

fn go_ref_type(reference: Option<&str>, path: &str) -> String {
    let reference = reference.unwrap_or_else(|| panic!("missing ref in {path}"));
    let mut parts = reference.split('.');
    let _prefix = parts.next();
    match (parts.next(), parts.next()) {
        (Some(name), None) if valid_go_identifier(name) => name.to_string(),
        _ => panic!("invalid ref {reference:?} in {path}"),
    }
}
