use json_node_derive::{FromJsonNode, ToJsonNode};
use jsonparser::{FromJsonNode as FromJsonNodeTrait, ToJsonNode as ToJsonNodeTrait};

#[derive(ToJsonNode, FromJsonNode)]
struct Record {
    #[json_properties(name = "recordName")]
    name: String,
    #[json_properties(default = 10)]
    count: u32,
    #[json_properties(ignore, default = None)]
    optional_note: Option<String>,
}

#[derive(ToJsonNode, FromJsonNode)]
struct GenericRecord<T: ToJsonNodeTrait + FromJsonNodeTrait> {
    value: T,
}

fn main() {
    let _ = core::mem::size_of::<Record>();
    let _ = core::mem::size_of::<GenericRecord<u32>>();
}
