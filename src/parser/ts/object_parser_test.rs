use super::{object_parser::parse_object, parse};
use crate::schema::typ::{Schema, SchemaEnum, SchemaProp};

fn prop(name: &str, typ: &str, required: bool, array: bool) -> SchemaProp {
    SchemaProp {
        name: name.into(),
        go_name: name.to_string(),
        typ: typ.into(),
        required,
        array,
        desc: String::new(),
        go_typ: String::new(),
        decimals: None,
        ref_: None,
        bson_name: None,
        json_name: None,
        hmap_typ: None,
    }
}

fn schema(props: Vec<SchemaProp>) -> Schema {
    Schema {
        r_path: "example.Profile".into(),
        name: "Profile".into(),
        pascal_name: "Profile".into(),
        typ: String::new(),
        props,
        enums: vec![],
    }
}

#[test]
fn generates_fields_defaults_packing_and_object_copies() {
    let mut name = prop("name", "string", true, false);
    name.desc = "display name".into();
    let mut score = prop("scores", "f32", false, true);
    score.decimals = Some(100.0);
    let mut friends = prop("friends", "object", true, true);
    friends.ref_ = Some("example.Person".into());
    let output = parse_object(&schema(vec![name, score, friends]));

    assert_eq!(output.path, "obj_Profile.ts");
    for expected in [
        "export interface ProfileT",
        "name:    string; /** display name */",
        "scores:  Array<number> | undefined;",
        "friends: Array<Person>;",
        "name:    \"\",",
        "scores:  undefined,",
        "friends: [],",
        "Minibin.packString(result, this.name, 0)",
        "Minibin.packFloat32(result, this.scores[i], 1, 100)",
        "(value as number) / 100",
        "return v.copy()",
        "Person.unpack(value as number[])",
    ] {
        assert!(output.content.contains(expected), "missing {expected:?}");
    }
}

#[test]
fn generates_float_and_object_maps() {
    let mut scores = prop("scores", "hmap", false, false);
    scores.hmap_typ = Some("f64".into());
    scores.decimals = Some(1000.0);
    let mut people = prop("people", "hmap", true, false);
    people.hmap_typ = Some("object".into());
    people.ref_ = Some("example.Person".into());
    let output = parse_object(&schema(vec![scores, people]));
    for expected in [
        "Record<string, number> | undefined",
        "Record<string, Person>",
        "Minibin.packFloat64(b, val, 0, 1000)",
        "Minibin.unpackInt64(d.value, 2)",
        "data / 1000",
        "Minibin.packObject(b, val.pack(), 0)",
        "Person.unpack(d.value)",
    ] {
        assert!(output.content.contains(expected), "missing {expected:?}");
    }
}

#[test]
fn type_variants_and_combined_output() {
    let types = [
        "string", "i32", "i64", "u32", "u64", "f32", "f64", "bool", "bytes", "enum", "object",
    ];
    for typ in types {
        for required in [false, true] {
            for array in [false, true] {
                let mut field = prop("field", typ, required, array);
                field.decimals = Some(100.0);
                field.ref_ = Some("example.Person".into());
                let output = parse_object(&schema(vec![field]));
                assert!(
                    output.content.contains("export class Profile"),
                    "{typ} {required} {array}"
                );
            }
        }
        let mut field = prop("field", "hmap", true, false);
        field.hmap_typ = Some(typ.into());
        field.ref_ = Some("example.Person".into());
        assert!(
            parse_object(&schema(vec![field]))
                .content
                .contains("Record<string, ")
        );
    }
    let mut enum_schema = schema(vec![]);
    enum_schema.name = "Status".into();
    enum_schema.pascal_name = "Status".into();
    enum_schema.enums.push(SchemaEnum {
        name: "Ready".into(),
        go_name: String::new(),
        value: None,
    });
    let output = parse(&mut vec![
        schema(vec![prop("name", "string", true, false)]),
        enum_schema,
    ]);
    assert_eq!(output.len(), 1);
    assert_eq!(output[0].path, "minibin_generated.ts");
    assert!(output[0].content.contains("export class Profile"));
    assert!(output[0].content.contains("Status"));
}

#[test]
#[should_panic(expected = "invalid ref")]
fn rejects_invalid_references() {
    let mut field = prop("friend", "object", true, false);
    field.ref_ = Some("invalid".into());
    parse_object(&schema(vec![field]));
}
