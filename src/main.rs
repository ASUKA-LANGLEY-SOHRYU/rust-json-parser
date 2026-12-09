use jsonparser::{FromJson, FromJsonNode, ToJson, ToJsonNode};

#[derive(Debug, ToJsonNode, FromJsonNode)]
struct User {
    #[json_properties(name="username")]
    name: String,
    #[json_properties(ignore, default = 100)]
    age: u8,
    email: String,
    #[json_properties(ignore, default = "***".to_owned(), name="pass")]
    password: String,
    #[json_properties(ignore, default=None)]
    data: core::option::Option<SomeData<i128>>,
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
    let user2 = match User::from_json(&user.to_json()) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("{}", err);
            return;
        }
    };
    println!("{:?}", user2)
}
