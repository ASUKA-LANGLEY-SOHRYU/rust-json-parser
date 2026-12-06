use std::collections::HashMap;

use jsonparser::{
    FromJson, FromJsonNode, JsonNode, JsonParser, JsonSerializer, ToJson, ToJsonNode,
};

#[derive(Debug)]
struct User {
    name: String,
    age: u8,
    email: String,
    password: String,
}

macro_rules! field_name {
    ($object:ident.$field:ident) => {
        stringify!($field)
    };
}

impl ToJsonNode for User {
    fn to_json_node(&self) -> JsonNode {
        JsonNode::Object(HashMap::from([
            (field_name!(self.name).to_string(), self.name.to_json_node()),
            (field_name!(self.age).to_string(), self.age.to_json_node()),
            (
                field_name!(self.email).to_string(),
                self.email.to_json_node(),
            ),
            (
                field_name!(self.password).to_string(),
                JsonNode::String("***".to_owned()),
            ),
        ]))
    }
}

impl FromJsonNode for User {
    fn from_json_node(node: JsonNode) -> Result<Self, String> {
        let JsonNode::Object(mut map) = node else {
            return Err("Should be object!".to_owned());
        };

        if map.len() != 4 {
            return Err("Object should have 4 keys!".to_owned());
        }

        let name = map
            .remove(field_name!(self.name))
            .ok_or(format!("Should have \"{}\" key!", field_name!(self.name)))?;

        let age = map
            .remove(field_name!(self.age))
            .ok_or(format!("Should have \"{}\" key!", field_name!(self.age)))?;

        let email = map
            .remove(field_name!(self.email))
            .ok_or(format!("Should have \"{}\" key!", field_name!(self.email)))?;

        let password = map.remove(field_name!(self.password)).ok_or(format!(
            "Should have \"{}\" key!",
            field_name!(self.password)
        ))?;

        let user = User {
            name: String::from_json_node(name)?,
            age: u8::from_json_node(age)?,
            email: String::from_json_node(email)?,
            password: String::from_json_node(password)?,
        };

        Ok(user)
    }
}

fn main() {
    let val = match JsonParser::parse_file("samples/json1.json") {
        Ok(value) => {
            println!("{value:#?}");
            value
        }
        Err(error) => {
            eprintln!("JSON parse error: {error}");
            return;
        }
    };

    let serializer = JsonSerializer::create(&val);
    let json = serializer.to_pretty_json();
    println!("{}", json);

    let user = User {
        name: "Mike".to_owned(),
        age: 67,
        email: "email@67.com".to_owned(),
        password: "secret".to_owned(),
    };
    println!("{}", user.password);
    println!("{}", user.to_json());

    let user2 = User::from_json(&user.to_json());
    println!("{:?}", user2)
}
