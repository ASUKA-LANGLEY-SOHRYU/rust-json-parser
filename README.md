# jsonparser

[Русская версия](README.ru.md)

A minimal JSON parser written in Rust. It parses JSON text or a UTF-8 file into a tree of values: `null`, booleans, numbers, strings, arrays, and objects. The parser also validates JSON and returns an error for invalid input.

## Build and run

Install [Rust](https://www.rust-lang.org/tools/install) with Cargo.

```bash
cargo build
cargo run
```

By default, the program reads `samples/json1.json` and prints the parsed tree to the console.

## Tests

```bash
cargo test
```

## Use as a library

```rust
use jsonparser::{JsonParser, JsonSerializer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let value = JsonParser::parse_str(r#"{"hello": "world"}"#)?;
    println!("{value:#?}");

    let serializer = JsonSerializer::create(&value);
    println!("{}", serializer.to_json());
    println!("{}", serializer.to_pretty_json());

    Ok(())
}
```

To read JSON from a file, use `JsonParser::parse_file("path/to/file.json")`.

`JsonSerializer::create(&value)` creates a serializer for a `JsonNode`. The `to_json()` method returns a compact JSON string, while `to_pretty_json()` returns a formatted string with indentation.

## Converting structures

The `ToJson` and `FromJson` traits convert values to JSON strings and create values from JSON strings. For a custom structure, implement `ToJsonNode` and `FromJsonNode`; `ToJson` and `FromJson` then provide the `to_json()` and `from_json()` methods.

```rust
use std::collections::HashMap;
use jsonparser::{
    FromJson, FromJsonNode, JsonNode, ToJson, ToJsonNode,
};

struct User {
    name: String,
    age: u8,
}

impl ToJsonNode for User {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::Object(HashMap::from([
            ("name".to_string(), self.name.to_json_node()),
            ("age".to_string(), self.age.to_json_node()),
        ]))
    }
}

impl FromJsonNode for User {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        let JsonNode::Object(mut fields) = node else {
            return Err("expected a JSON object".into());
        };

        let name = String::from_json_node(
            fields.remove("name").ok_or("missing field `name`")?,
        )?;
        let age = u8::from_json_node(
            fields.remove("age").ok_or("missing field `age`")?,
        )?;

        Ok(Self { name, age })
    }
}

fn main() -> Result<(), String> {
    let user = User {
        name: "Anya".into(),
        age: 15,
    };

    let json = user.to_json();
    let restored = User::from_json(&json)?;
    Ok(())
}
```

Implementations are provided for `bool`, `String`, integer types, `f32`, `f64`, `Option<T>`, `Vec<T>`, and `HashMap<String, T>`. These types can be used inside custom `ToJsonNode` and `FromJsonNode` implementations, as shown above. When serialized, `NaN` and infinity become `null`, since JSON has no numeric representation for them.

## Derive macros for structures

The `json_node_derive` crate provides the `ToJsonNode` and `FromJsonNode` derive macros. They automatically implement the corresponding traits for structs with named fields: fields are converted to JSON object properties, and JSON property values are converted back to the field types when parsing. Field types must implement the corresponding trait. The macros support only structs with named fields.

Use `#[json_properties(...)]` on a field to customize its JSON property:

| Option | Effect |
| --- | --- |
| `name = "property"` | Use the given JSON property name instead of the Rust field name. |
| `ignore` | Omit the field from the object produced by `ToJsonNode`. |
| `default = expression` | In `FromJsonNode`, use the expression if the property is missing. |

Without a default, a missing property causes deserialization to return an error. The `ignore` option currently affects serialization; deserialization still expects the field unless a default is provided.

```rust
use jsonparser::{FromJson, ToJson};
use json_node_derive::{FromJsonNode, ToJsonNode};

#[derive(ToJsonNode, FromJsonNode)]
struct User {
    name: String,
    age: u8,
    address: Address,
}

#[derive(ToJsonNode, FromJsonNode)]
struct Address {
    city: String,
    street: String,
}

fn main() -> Result<(), String> {
    let user = User {
        name: "Anya".into(),
        age: 15,
        address: Address {
            city: "Moscow".into(),
            street: "Tverskaya".into(),
        },
    };

    let json = user.to_json();
    let restored = User::from_json(&json)?;
    Ok(())
}
```

`ToJson` and `FromJson` provide the `to_json()` and `from_json()` methods on top of the generated implementations. Add `json_node_derive` to your project's dependencies to use the macros.
