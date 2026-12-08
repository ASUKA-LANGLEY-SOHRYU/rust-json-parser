use crate::JsonNode;

/// Converts a Rust value directly into a JSON string.
///
/// Implement [`ToJsonNode`] for the type; this trait then provides `to_json` and `to_pretty_json`.
pub trait ToJson: ToJsonNode {
    /// Converts `self` to a compact JSON string.
    fn to_json(&self) -> String {
        crate::JsonSerializer::create(&self.to_json_node()).to_json()
    }

    /// Converts `self` to a pretty JSON string.
    fn to_pretty_json(&self) -> String {
        crate::JsonSerializer::create(&self.to_json_node()).to_pretty_json()
    }
}

impl<T: ToJsonNode + ?Sized> ToJson for T {}

/// Parses a JSON string and converts it into a Rust value.
///
/// Implement [`FromJsonNode`] for the type; this trait then provides
/// `from_json`.
pub trait FromJson: FromJsonNode {
    /// Parses `json` and constructs `Self`.
    fn from_json(json: &str) -> Result<Self, String> {
        let node = crate::JsonParser::parse_str(json).map_err(|error| error.to_string())?;
        Self::from_json_node(node)
    }
}

impl<T: FromJsonNode> FromJson for T {}

/// Converts a Rust value into the library's JSON value tree.
///
/// Implement this trait for a type to make it serializable with
/// [`crate::JsonSerializer`].
pub trait ToJsonNode {
    /// Converts `self` into a [`JsonNode`].
    fn to_json_node(&self) -> JsonNode;
}

/// Constructs a Rust value from the library's JSON value tree.
///
/// Implement this trait for a type to make it constructible from parsed JSON.
pub trait FromJsonNode: Sized {
    /// Converts a [`JsonNode`] into `Self`, returning an error if its shape or
    /// contents do not match the target type.
    fn from_json_node(node: JsonNode) -> Result<Self, String>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    struct User {
        name: String,
    }

    impl ToJsonNode for User {
        fn to_json_node(&self) -> JsonNode {
            JsonNode::Object(HashMap::from([(
                "name".to_string(),
                JsonNode::String(self.name.clone()),
            )]))
        }
    }

    impl FromJsonNode for User {
        fn from_json_node(node: JsonNode) -> Result<Self, String> {
            let JsonNode::Object(mut fields) = node else {
                return Err("expected an object".into());
            };
            let Some(JsonNode::String(name)) = fields.remove("name") else {
                return Err("expected a string field `name`".into());
            };
            Ok(Self { name })
        }
    }

    #[test]
    fn converts_struct_to_json_string() {
        let user = User { name: "Ada".into() };
        assert_eq!(user.to_json(), r#"{"name":"Ada"}"#);
    }

    #[test]
    fn creates_struct_from_json_string() {
        let user = User::from_json(r#"{"name":"Ada"}"#).unwrap();
        assert_eq!(user.name, "Ada");
    }

    #[test]
    fn returns_error_for_invalid_json_or_incompatible_shape() {
        assert!(User::from_json("{").is_err());
        assert!(User::from_json(r#"{"name":1}"#).is_err());
    }
}
