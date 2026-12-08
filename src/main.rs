use json_node_derive::{FromJsonNode, ToJsonNode};
use jsonparser::{FromJson, FromJsonNode, ToJson, ToJsonNode};

#[derive(Debug, ToJsonNode, FromJsonNode)]
struct User {
    name: String,
    age: u8,
    email: String,
    password: String,
    data: Option<SomeData<i128>>,
}

#[derive(Debug, ToJsonNode, FromJsonNode)]
struct SomeData<T: ToJsonNode + FromJsonNode> {
    aboba: Vec<T>,
}

fn main() {
    // let val = match JsonParser::parse_file("samples/json1.json") {
    //     Ok(value) => {
    //         println!("{value:#?}");
    //         value
    //     }
    //     Err(error) => {
    //         eprintln!("JSON parse error: {error}");
    //         return;
    //     }
    // };

    // let serializer = JsonSerializer::create(&val);
    // let json = serializer.to_pretty_json();
    // println!("{}", json);

    let some_data = SomeData {
        aboba: vec![1, 2, 3],
    };

    let user = User {
        name: "Mike".to_owned(),
        age: 67,
        email: "email@67.com".to_owned(),
        password: "secret".to_owned(),
        data: Some(some_data),
    };
    println!("{}", user.to_pretty_json());
    let Ok(user2) = User::from_json(&user.to_json()) else {
        eprintln!("Unable to parse!");
        return;
    };
    println!("{:?}", user2)
}
