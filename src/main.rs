mod benchmark;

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
    if let Err(error) = benchmark::run("samples/large-file.json", 100) {
        eprintln!("Benchmark failed: {error}");
    }
}
