use std::collections::HashMap;

use crate::{FromJsonNode, JsonNode, ToJsonNode};

impl ToJsonNode for bool {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::Bool(*self)
    }
}

impl FromJsonNode for bool {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        match node {
            JsonNode::Bool(value) => Ok(value),
            _ => Err("expected a JSON boolean".into()),
        }
    }
}

impl ToJsonNode for String {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::String(self.clone())
    }
}

impl FromJsonNode for String {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        match node {
            JsonNode::String(value) => Ok(value),
            _ => Err("expected a JSON string".into()),
        }
    }
}

impl ToJsonNode for str {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::String(self.to_owned())
    }
}

impl<T: ToJsonNode> ToJsonNode for Option<T> {
    fn to_json_node(&self) -> JsonNode {
        match self {
            Some(value) => value.to_json_node(),
            None => JsonNode::Null,
        }
    }
}

impl<T: FromJsonNode> FromJsonNode for Option<T> {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        match node {
            JsonNode::Null => Ok(None),
            value => T::from_json_node(value).map(Some),
        }
    }
}

impl<T: ToJsonNode> ToJsonNode for Vec<T> {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::Array(self.iter().map(ToJsonNode::to_json_node).collect())
    }
}

impl<T: FromJsonNode> FromJsonNode for Vec<T> {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        match node {
            JsonNode::Array(values) => values.into_iter().map(T::from_json_node).collect(),
            _ => Err("expected a JSON array".into()),
        }
    }
}

impl<T: ToJsonNode> ToJsonNode for HashMap<String, T> {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::Object(
            self.iter()
                .map(|(key, value)| (key.clone(), value.to_json_node()))
                .collect(),
        )
    }
}

impl<T: FromJsonNode> FromJsonNode for HashMap<String, T> {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        match node {
            JsonNode::Object(fields) => fields
                .into_iter()
                .map(|(key, value)| T::from_json_node(value).map(|value| (key, value)))
                .collect(),
            _ => Err("expected a JSON object".into()),
        }
    }
}

macro_rules! impl_integer_json {
    ($($type:ty),+ $(,)?) => {
        $(
            impl ToJsonNode for $type {
                fn to_json_node(&self) -> JsonNode {
                    JsonNode::Number(self.to_string())
                }
            }

            impl FromJsonNode for $type {
                fn from_json_node(node: JsonNode) -> Result<Self, String> {
                    match node {
                        JsonNode::Number(value) => value
                            .parse::<$type>()
                            .map_err(|_| concat!("JSON number is out of range for ", stringify!($type)).into()),
                        _ => Err("expected a JSON number".into()),
                    }
                }
            }
        )+
    };
}

impl_integer_json!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);

macro_rules! impl_float_json {
    ($($type:ty),+ $(,)?) => {
        $(
            impl ToJsonNode for $type {
                fn to_json_node(&self) -> JsonNode {
                    if self.is_finite() {
                        JsonNode::Number(self.to_string())
                    } else {
                        // JSON has no representations for NaN or infinity.
                        JsonNode::Null
                    }
                }
            }

            impl FromJsonNode for $type {
                fn from_json_node(node: JsonNode) -> Result<Self, String> {
                    match node {
                        JsonNode::Number(value) => {
                            let number = value
                                .parse::<$type>()
                                .map_err(|_| concat!("invalid JSON number for ", stringify!($type)))?;
                            if number.is_finite() {
                                Ok(number)
                            } else {
                                Err(concat!("JSON number is out of range for ", stringify!($type)).into())
                            }
                        }
                        _ => Err("expected a JSON number".into()),
                    }
                }
            }
        )+
    };
}

impl_float_json!(f32, f64);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FromJson, ToJson};

    #[test]
    fn converts_primitive_types_to_and_from_json() {
        assert_eq!(true.to_json(), "true");
        assert!(!bool::from_json("false").unwrap());
        assert_eq!(27_i32.to_json(), "27");
        assert_eq!(i32::from_json("-27").unwrap(), -27);
        assert_eq!(1.25_f32.to_json(), "1.25");
        assert_eq!(f64::from_json("2.5e1").unwrap(), 25.0);
        assert_eq!("hello".to_json(), r#""hello""#);
        assert_eq!(String::from_json(r#""hello""#).unwrap(), "hello");
    }

    #[test]
    fn converts_optional_and_vector_types() {
        assert_eq!(Option::<i32>::None.to_json(), "null");
        assert_eq!(Option::<i32>::from_json("null").unwrap(), None);
        assert_eq!(Option::<i32>::from_json("5").unwrap(), Some(5));
        assert_eq!(vec![1_i32, 2, 3].to_json(), "[1,2,3]");
        assert_eq!(Vec::<i32>::from_json("[1,2,3]").unwrap(), vec![1, 2, 3]);
    }

    #[test]
    fn converts_string_keyed_maps() {
        let value = HashMap::from([("answer".to_string(), 42_i32)]);
        assert_eq!(value.to_json(), r#"{"answer":42}"#);

        let parsed = HashMap::<String, i32>::from_json(r#"{"answer":42}"#).unwrap();
        assert_eq!(parsed.get("answer"), Some(&42));
    }

    #[test]
    fn rejects_incompatible_json_types_and_out_of_range_numbers() {
        assert!(bool::from_json("1").is_err());
        assert!(Vec::<i32>::from_json("{}").is_err());
        assert!(u8::from_json("-1").is_err());
        assert!(i32::from_json("1.5").is_err());
        assert!(f32::from_json("1e100").is_err());
        assert_eq!(f64::NAN.to_json(), "null");
    }
}
