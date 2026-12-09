use json_node_derive::{FromJsonNode, ToJsonNode};
use jsonparser::{FromJsonNode as FromJsonNodeTrait, JsonNode, ToJsonNode as ToJsonNodeTrait};

#[derive(ToJsonNode, FromJsonNode)]
struct MacroSample {
    #[json_properties(name = "wireName")]
    name: String,
    #[json_properties(ignore, default = 7)]
    internal_value: u32,
}

#[test]
fn derives_serialize_renamed_and_ignored_fields() {
    let value = MacroSample {
        name: "sample".to_owned(),
        internal_value: 42,
    };

    let JsonNode::Object(object) = value.to_json_node() else {
        panic!("derived serializer should return an object");
    };

    assert_eq!(object.len(), 1);
    assert_eq!(
        object.get("wireName"),
        Some(&JsonNode::String("sample".into()))
    );
    assert!(!object.contains_key("name"));
    assert!(!object.contains_key("internal_value"));
}

#[test]
fn derives_deserialize_renamed_fields_and_use_defaults() {
    let value = MacroSample::from_json_node(JsonNode::Object(
        [("wireName".to_owned(), JsonNode::String("sample".into()))].into(),
    ))
    .unwrap();

    assert_eq!(value.name, "sample");
    assert_eq!(value.internal_value, 7);
}

#[test]
fn deserialization_reports_missing_required_property() {
    let error = MacroSample::from_json_node(JsonNode::Object(Default::default()))
        .err()
        .unwrap();
    assert!(error.contains("wireName"));
}

#[test]
fn derives_support_generic_structs() {
    #[derive(ToJsonNode, FromJsonNode)]
    struct Wrapper<T: ToJsonNodeTrait + FromJsonNodeTrait> {
        value: T,
    }

    let value = Wrapper { value: 12_u32 };
    let node = value.to_json_node();
    let restored = Wrapper::<u32>::from_json_node(node).unwrap();
    assert_eq!(restored.value, 12);
}

#[test]
fn ui_tests() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/pass/*.rs");
    cases.compile_fail("tests/ui/fail/*.rs");
}
