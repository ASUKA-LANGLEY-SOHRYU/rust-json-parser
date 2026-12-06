use jsonparser::{JsonParser, JsonSerializer};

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
}
