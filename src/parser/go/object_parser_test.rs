use super::object_parser::parse_object;
use crate::schema::typ::{Schema, SchemaProp};

fn prop(name: &str, go_name: &str, typ: &str, required: bool, array: bool) -> SchemaProp {
    SchemaProp {
        desc: String::new(),
        name: name.into(),
        go_name: go_name.into(),
        typ: typ.into(),
        go_typ: String::new(),
        decimals: None,
        ref_: None,
        required,
        array,
        bson_name: None,
        json_name: None,
        hmap_typ: None,
    }
}

fn object(props: Vec<SchemaProp>) -> Schema {
    Schema {
        r_path: "api/user-profile.v1".into(),
        name: "Profile".into(),
        pascal_name: "Profile".into(),
        typ: String::new(),
        props,
        enums: vec![],
    }
}

#[test]
fn generates_struct_and_updates_property_types() {
    let mut name = prop("name", "Name", "string", true, false);
    name.json_name = Some("fullName".into());
    name.desc = "display name".into();
    let mut friend = prop("friend", "Friend", "object", false, false);
    friend.ref_ = Some(".Profile".into());
    let mut schema = object(vec![
        name,
        prop("scores", "Scores", "i32", false, true),
        friend,
    ]);

    let output = parse_object(&mut schema);
    assert_eq!(output.path, "obj_api_user_profile_v1.go");
    assert_eq!(
        schema
            .props
            .iter()
            .map(|p| p.go_typ.as_str())
            .collect::<Vec<_>>(),
        ["string", "[]*int32", "*Profile"]
    );
    assert!(output.content.contains("type Profile struct {"));
    assert!(output.content.contains("json:\"fullName,omitempty\""));
    assert!(output.content.contains("// display name"));
    assert!(output.content.contains("func (o *Profile) Pack() []byte"));
    assert!(output.content.contains("func ProfileUnpack("));
    assert!(output.content.contains("o.Friend.Copy()"));
}

#[test]
fn generates_each_type_for_required_optional_and_arrays() {
    let types = [
        "string", "i32", "i64", "u32", "u64", "f32", "f64", "bool", "enum", "object", "bytes",
    ];
    for typ in types {
        for required in [false, true] {
            for array in [false, true] {
                let mut field = prop("field", "Field", typ, required, array);
                field.decimals = Some(100.0);
                if typ == "enum" || typ == "object" {
                    field.ref_ = Some(".Example".into());
                }
                let mut schema = object(vec![field]);
                let output = parse_object(&mut schema);
                assert!(
                    output.content.contains("type Profile struct {"),
                    "{typ} {required} {array}"
                );
                assert!(!schema.props[0].go_typ.is_empty());
            }
        }
    }
    for typ in types {
        for required in [false, true] {
            let mut field = prop("field", "Field", "hmap", required, false);
            field.hmap_typ = Some(typ.into());
            field.decimals = Some(100.0);
            if typ == "enum" || typ == "object" {
                field.ref_ = Some(".Example".into());
            }
            let mut schema = object(vec![field]);
            let output = parse_object(&mut schema);
            assert!(
                output.content.contains("type Profile struct {"),
                "hmap {typ} {required}"
            );
            assert!(schema.props[0].go_typ.contains("map[string]"));
        }
    }
}

#[test]
fn generates_float_and_map_packing_and_unpacking() {
    let mut float = prop("price", "Price", "f32", false, false);
    float.decimals = Some(100.0);
    let mut map = prop("counts", "Counts", "hmap", false, false);
    map.hmap_typ = Some("i32".into());
    let mut schema = object(vec![float, map]);
    let output = parse_object(&mut schema);

    assert!(output.content.contains("PackFloat32(*o.Price, 0, 100)"));
    assert!(output.content.contains("float32(ud) / 100"));
    assert!(output.content.contains("PackHMap(k, PackInt32(v, 0), 1)"));
    assert!(output.content.contains("UnpackInt32(d.Value, 2)"));
    assert_eq!(schema.props[1].go_typ, "*map[string]int32");
}

#[test]
#[should_panic(expected = "duplicate Go property name")]
fn rejects_duplicate_go_names() {
    parse_object(&mut object(vec![
        prop("first", "Same", "string", true, false),
        prop("second", "Same", "bool", true, false),
    ]));
}

#[test]
#[should_panic(expected = "invalid Go constructor parameter")]
fn rejects_go_keyword_as_constructor_parameter() {
    parse_object(&mut object(vec![prop(
        "type", "Type", "string", true, false,
    )]));
}

#[test]
#[should_panic(expected = "invalid ref")]
fn rejects_invalid_references() {
    let mut field = prop("field", "Field", "object", true, false);
    field.ref_ = Some(".bad.name".into());
    parse_object(&mut object(vec![field]));
}
