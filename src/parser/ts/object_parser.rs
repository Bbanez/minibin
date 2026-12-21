use crate::{
    parser::main::ParserOutputItem,
    schema::typ::{Schema, SchemaProp},
    string_templates::*,
    utils::string::to_pascal_case,
};

pub fn parse_object(sch: &Schema) -> ParserOutputItem {
    let longest_name_len = sch
        .props
        .iter()
        .map(|p| p.go_name.len())
        .max()
        .unwrap_or(1)
        .max(1);
    let mut copy_values = Vec::new();
    let mut empty_values = Vec::new();
    let mut getters_setters = Vec::new();
    let mut map_values = Vec::new();
    let mut pack_cases = Vec::new();
    let mut set_cases = Vec::new();
    let mut values = Vec::new();

    for (pos, prop) in sch.props.iter().enumerate() {
        let pos = pos.to_string();
        let root_typ =
            mini_typ_to_ts_typ(&prop.typ, prop.hmap_typ.as_deref(), prop.ref_.as_deref());
        let mut typ = if prop.array && prop.typ != "hmap" {
            format!("Array<{root_typ}>")
        } else {
            root_typ.clone()
        };
        if !prop.required {
            typ.push_str(" | undefined");
        }
        let indent = " ".repeat((longest_name_len + 1).saturating_sub(prop.name.len()));
        let desc = if prop.desc.is_empty() {
            String::new()
        } else {
            format!(" /** {} */", prop.desc)
        };
        values.push(ts_struct_value::ts_struct_value(
            &desc, &indent, &prop.name, &typ,
        ));
        map_values.push(ts_struct_map_value::ts_struct_map_value(
            &indent, &prop.name,
        ));
        getters_setters.push(ts_struct_get_set::ts_struct_get_set(
            &to_pascal_case(&prop.name),
            &prop.name,
            &typ,
        ));

        if prop.typ == "hmap" {
            empty_values.push(ts_struct_empty_value::ts_struct_empty_value(
                &indent,
                &prop.name,
                if prop.required { "{}" } else { "undefined" },
            ));
            let hmap_typ = prop.hmap_typ.as_deref().expect("missing hmap type");
            let (pack_fn, unpack_fn) = match hmap_typ {
                "string" => ("packString", "unpackString"),
                "i32" => ("packInt32", "unpackInt32"),
                "i64" => ("packInt64", "unpackInt64"),
                "u32" => ("packUint32", "unpackUint32"),
                "u64" => ("packUint64", "unpackUint64"),
                "f32" => ("packFloat32", "unpackInt32"),
                "f64" => ("packFloat64", "unpackInt64"),
                "bool" => ("packBool", "unpackBool"),
                "enum" => ("packEnum", "unpackEnum"),
                "bytes" => ("packBytes", "unpackBytes"),
                "object" => ("packObject", ""),
                // The Go parser emits no copy, pack, or unpack case for bytes maps.
                _ => continue,
            };
            let method = if hmap_typ == "object" { ".copy()" } else { "" };
            copy_values.push(copy_hmap_value(prop, method));
            let divider = if matches!(hmap_typ, "f32" | "f64") {
                prop.decimals.unwrap_or(0.0).to_string()
            } else {
                String::new()
            };
            let pack_divider = if divider.is_empty() {
                String::new()
            } else {
                format!(", {divider}")
            };
            let unpack_divider = if divider.is_empty() {
                String::new()
            } else {
                format!(" / {divider}")
            };
            let pack_method = if hmap_typ == "object" { ".pack()" } else { "" };
            pack_cases.push(pack_hmap(prop, &pos, pack_fn, pack_method, &pack_divider));
            if hmap_typ == "object" {
                let ref_type = ts_ref_type(prop.ref_.as_deref(), "");
                set_cases.push(if prop.required {
                    ts_struct_set_prop_at_pos_prim_hmap_obj_req::ts_struct_set_prop_at_pos_prim_hmap_obj_req(&pos, &prop.name, ref_type)
                } else {
                    ts_struct_set_prop_at_pos_prim_hmap_obj_opt::ts_struct_set_prop_at_pos_prim_hmap_obj_opt(&pos, &prop.name, ref_type)
                });
            } else {
                set_cases.push(set_hmap(prop, &pos, unpack_fn, &unpack_divider));
            }
            continue;
        }

        let (empty, pack_fn, copy_method, pack_method) = match prop.typ.as_str() {
            "string" => ("\"\"".to_string(), "packString", "", ""),
            "i32" => ("0".into(), "packInt32", "", ""),
            "i64" => ("BigInt(0)".into(), "packInt64", "", ""),
            "u32" => ("0".into(), "packUint32", "", ""),
            "u64" => ("BigInt(0)".into(), "packUint64", "", ""),
            "f32" => ("0".into(), "packFloat32", "", ""),
            "f64" => ("0".into(), "packFloat64", "", ""),
            "bool" => ("false".into(), "packBool", "", ""),
            "bytes" => ("[]".into(), "packBytes", "", ""),
            "enum" => (format!("{root_typ}Default()"), "packEnum", "", ""),
            "object" => (
                format!("{root_typ}.newEmpty()"),
                "packObject",
                ".copy()",
                ".pack()",
            ),
            _ => unreachable!(),
        };
        copy_values.push(copy_value(prop, copy_method));
        let empty = if !prop.required {
            "undefined"
        } else if prop.array {
            "[]"
        } else {
            &empty
        };
        empty_values.push(ts_struct_empty_value::ts_struct_empty_value(
            &indent, &prop.name, empty,
        ));
        let divider = if matches!(prop.typ.as_str(), "f32" | "f64") {
            prop.decimals.unwrap_or(0.0).to_string()
        } else {
            String::new()
        };
        let pack_divider = if divider.is_empty() {
            String::new()
        } else {
            format!(", {divider}")
        };
        let unpack_divider = if divider.is_empty() {
            String::new()
        } else {
            format!(" / {divider}")
        };
        pack_cases.push(pack_prim(prop, &pos, &pack_divider, pack_method, pack_fn));
        if prop.typ == "object" {
            set_cases.push(match (prop.array, prop.required) {
                (true, true) => {
                    ts_struct_set_prop_at_pos_obj_arr_req::ts_struct_set_prop_at_pos_obj_arr_req(
                        &pos, &prop.name, &root_typ,
                    )
                }
                (true, false) => {
                    ts_struct_set_prop_at_pos_obj_arr_opt::ts_struct_set_prop_at_pos_obj_arr_opt(
                        &pos, &prop.name, &root_typ,
                    )
                }
                (false, _) => ts_struct_set_prop_at_pos_obj::ts_struct_set_prop_at_pos_obj(
                    &pos, &prop.name, &root_typ,
                ),
            });
        } else {
            set_cases.push(set_prim(prop, &pos, &root_typ, &unpack_divider));
        }
    }

    ParserOutputItem {
        path: format!("obj_{}.ts", sch.pascal_name),
        content: ts_struct::ts_struct(
            &copy_values.join("\n"),
            &empty_values.join("\n"),
            &getters_setters.join("\n\n"),
            &map_values.join("\n"),
            &sch.pascal_name,
            &pack_cases.join("\n"),
            &set_cases.join("\n"),
            "",
            &values.join("\n"),
        ),
    }
}

fn copy_value(prop: &SchemaProp, method: &str) -> String {
    let name = &prop.name;
    match (prop.array, prop.required) {
        (true, true) => ts_struct_copy_value_req_arr::ts_struct_copy_value_req_arr(method, name),
        (true, false) => ts_struct_copy_value_opt_arr::ts_struct_copy_value_opt_arr(method, name),
        (false, true) => ts_struct_copy_value_req::ts_struct_copy_value_req(method, name),
        (false, false) => ts_struct_copy_value_opt::ts_struct_copy_value_opt(method, name),
    }
}

fn copy_hmap_value(prop: &SchemaProp, method: &str) -> String {
    if prop.required {
        ts_struct_copy_value_hmap_req::ts_struct_copy_value_hmap_req(method, &prop.name)
    } else {
        ts_struct_copy_value_hmap_opt::ts_struct_copy_value_hmap_opt(method, &prop.name)
    }
}

fn pack_prim(prop: &SchemaProp, pos: &str, decimals: &str, method: &str, pack_fn: &str) -> String {
    let name = &prop.name;
    match (prop.array, prop.required) {
        (true, true) => ts_struct_pack_prim_arr_req::ts_struct_pack_prim_arr_req(
            decimals, method, pack_fn, pos, name,
        ),
        (true, false) => ts_struct_pack_prim_arr_opt::ts_struct_pack_prim_arr_opt(
            decimals, method, pack_fn, pos, name,
        ),
        (false, true) => {
            ts_struct_pack_prim_req::ts_struct_pack_prim_req(decimals, method, pack_fn, pos, name)
        }
        (false, false) => {
            ts_struct_pack_prim_opt::ts_struct_pack_prim_opt(decimals, method, pack_fn, pos, name)
        }
    }
}

fn pack_hmap(prop: &SchemaProp, pos: &str, pack_fn: &str, method: &str, divider: &str) -> String {
    if prop.required {
        ts_struct_pack_hmap_req::ts_struct_pack_hmap_req(divider, method, pack_fn, pos, &prop.name)
    } else {
        ts_struct_pack_hmap_opt::ts_struct_pack_hmap_opt(divider, method, pack_fn, pos, &prop.name)
    }
}

fn set_prim(prop: &SchemaProp, pos: &str, root_typ: &str, divider: &str) -> String {
    match (prop.array, prop.required) {
        (true, true) => {
            ts_struct_set_prop_at_pos_prim_arr_req::ts_struct_set_prop_at_pos_prim_arr_req(
                divider, pos, &prop.name, root_typ,
            )
        }
        (true, false) => {
            ts_struct_set_prop_at_pos_prim_arr_opt::ts_struct_set_prop_at_pos_prim_arr_opt(
                divider, pos, &prop.name, root_typ,
            )
        }
        (false, _) => ts_struct_set_prop_at_pos_prim::ts_struct_set_prop_at_pos_prim(
            divider, pos, &prop.name, root_typ,
        ),
    }
}

fn set_hmap(prop: &SchemaProp, pos: &str, unpack_fn: &str, divider: &str) -> String {
    if prop.required {
        ts_struct_set_prop_at_pos_prim_hmap_req::ts_struct_set_prop_at_pos_prim_hmap_req(
            divider, pos, &prop.name, unpack_fn,
        )
    } else {
        ts_struct_set_prop_at_pos_prim_hmap_opt::ts_struct_set_prop_at_pos_prim_hmap_opt(
            divider, pos, &prop.name, unpack_fn,
        )
    }
}

fn ts_ref_type<'a>(ref_: Option<&'a str>, path: &str) -> &'a str {
    let ref_ = ref_.unwrap_or_else(|| panic!("missing ref in {path}"));
    let parts: Vec<_> = ref_.split('.').collect();
    assert!(parts.len() == 2, "invalid ref {ref_:?} in {path}");
    parts[1]
}

fn mini_typ_to_ts_typ(typ: &str, hmap_typ: Option<&str>, ref_: Option<&str>) -> String {
    match typ {
        "string" => "string".into(),
        "i32" | "u32" | "f32" | "f64" => "number".into(),
        "i64" | "u64" => "bigint".into(),
        "bool" => "boolean".into(),
        "bytes" => "number[]".into(),
        "enum" | "object" => ts_ref_type(ref_, "").into(),
        "hmap" => {
            let hmap_typ = hmap_typ.expect("hmapTyp is nil for type hmap");
            let value = match hmap_typ {
                "string" => "string",
                "i32" | "u32" | "f32" | "f64" => "number",
                "i64" | "u64" => "bigint",
                "bool" => "bool",
                "bytes" => "number[]",
                "enum" | "object" => ts_ref_type(ref_, ""),
                _ => panic!("invalid hmapTyp: {hmap_typ}"),
            };
            format!("Record<string, {value}>")
        }
        _ => panic!("invalid miniTyp: {typ}"),
    }
}
