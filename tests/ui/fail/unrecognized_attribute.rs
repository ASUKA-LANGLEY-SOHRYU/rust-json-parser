use json_node_derive::ToJsonNode;

#[derive(ToJsonNode)]
struct InvalidAttribute {
    #[json_properties(unknown)]
    value: u32,
}

fn main() {}
