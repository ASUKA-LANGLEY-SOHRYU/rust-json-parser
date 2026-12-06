use std::collections::HashMap;

use crate::JsonNode;

pub struct JsonSerializer<'a> {
    json_value: &'a JsonNode,
}

impl<'a> JsonSerializer<'a> {
    pub fn create(json_value: &'a JsonNode) -> Self {
        JsonSerializer { json_value }
    }

    pub fn to_json(&self) -> String {
        self.serialize(false)
    }

    pub fn to_pretty_json(&self) -> String {
        self.serialize(true)
    }

    fn serialize(&self, pretty: bool) -> String {
        serialize_value(self.json_value, pretty, 0)
    }
}

fn serialize_value(value: &JsonNode, pretty: bool, nesting: usize) -> String {
    match value {
        JsonNode::Object(map) => serialize_object(map, pretty, nesting + 1),
        JsonNode::Array(vec) => serialize_array(vec, pretty, nesting + 1),
        JsonNode::Null => String::from("null"),
        JsonNode::Bool(true) => String::from("true"),
        JsonNode::Bool(false) => String::from("false"),
        JsonNode::String(s) => serialize_string(s),
        JsonNode::Number(n) => n.clone(),
    }
}

fn serialize_string(s: &str) -> String {
    let serialized: String = s
        .chars()
        .map(|c| match c {
            '"' => "\\\"".to_string(),
            '\\' => "\\\\".to_string(),
            '\n' => "\\n".to_string(),
            ch if ch <= '\u{1F}' => format!("\\u{:04x}", ch as u32),
            otr => otr.to_string(),
        })
        .collect();

    format!("\"{serialized}\"")
}

fn serialize_object(map: &HashMap<String, JsonNode>, pretty: bool, nesting: usize) -> String {
    let mut object = String::from('{');

    if pretty && !map.is_empty() {
        object.push('\n');
    }

    for (index, (name, value)) in map.iter().enumerate() {
        let str_value = serialize_value(value, pretty, nesting);
        let serialized_name = serialize_string(name);
        let mut pretty_space = "";

        if pretty {
            for _ in 0..nesting {
                object.push(' ');
            }

            pretty_space = " ";
        }

        object.push_str(&format!("{serialized_name}:{pretty_space}{str_value}"));

        if index != map.len() - 1 {
            object.push(',');
        }

        if pretty {
            object.push('\n');
        }
    }

    if pretty && !map.is_empty() {
        for _ in 0..(nesting - 1) {
            object.push(' ');
        }
    }

    object.push('}');

    object
}

fn serialize_array(vec: &[JsonNode], pretty: bool, nesting: usize) -> String {
    let mut array = String::from('[');

    if pretty && !vec.is_empty() {
        array.push('\n');
    }

    for (index, node) in vec.iter().enumerate() {
        if pretty {
            for _ in 0..nesting {
                array.push(' ');
            }
        }

        array.push_str(&serialize_value(node, pretty, nesting));

        if index != vec.len() - 1 {
            array.push(',');
        }

        if pretty {
            array.push('\n');
        }
    }

    if pretty && !vec.is_empty() {
        for _ in 0..(nesting - 1) {
            array.push(' ');
        }
    }

    array.push(']');

    array
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serialize(value: &JsonNode) -> String {
        JsonSerializer::create(value).to_json()
    }

    #[test]
    fn serializes_primitive_values() {
        assert_eq!(serialize(&JsonNode::Null), "null");
        assert_eq!(serialize(&JsonNode::Bool(true)), "true");
        assert_eq!(serialize(&JsonNode::Bool(false)), "false");
        assert_eq!(serialize(&JsonNode::Number("12.5".into())), "12.5");
        assert_eq!(serialize(&JsonNode::String("hello".into())), "\"hello\"");
    }

    #[test]
    fn escapes_quotes_backslashes_and_control_characters() {
        let value = JsonNode::String("quote: \" slash: \\ line:\n tab:\t".into());
        assert_eq!(
            serialize(&value),
            r#""quote: \" slash: \\ line:\n tab:\u0009""#
        );
    }

    #[test]
    fn preserves_unicode_characters() {
        assert_eq!(
            serialize(&JsonNode::String("Привет 😊".into())),
            "\"Привет 😊\""
        );
    }

    #[test]
    fn serializes_empty_and_non_empty_arrays() {
        assert_eq!(serialize(&JsonNode::Array(vec![])), "[]");
        assert_eq!(
            serialize(&JsonNode::Array(vec![
                JsonNode::Null,
                JsonNode::Bool(true),
                JsonNode::Number("3".into()),
            ])),
            "[null,true,3]"
        );
    }

    #[test]
    fn serializes_empty_and_non_empty_objects() {
        assert_eq!(serialize(&JsonNode::Object(HashMap::new())), "{}");

        let mut object = HashMap::new();
        object.insert("key".into(), JsonNode::String("value".into()));
        assert_eq!(serialize(&JsonNode::Object(object)), "{\"key\":\"value\"}");
    }

    #[test]
    fn serializes_nested_values_and_escapes_object_keys() {
        let mut object = HashMap::new();
        object.insert(
            "line\nbreak".into(),
            JsonNode::Array(vec![JsonNode::Bool(false), JsonNode::Null]),
        );

        assert_eq!(
            serialize(&JsonNode::Object(object)),
            "{\"line\\nbreak\":[false,null]}"
        );
    }
}
