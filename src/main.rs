use jsonparser::JsonParser;

fn main() {
    match JsonParser::parse_file("samples/json1.json") {
        Ok(value) => println!("{value:#?}"),
        Err(error) => eprintln!("JSON parse error: {error}"),
    }
}
