use proc_macro::TokenStream;
use quote::quote;
use syn::{Data::Struct, DeriveInput, Fields::Named, parse_macro_input};

#[proc_macro_derive(ToJsonNode)]
pub fn derive_to_json_node(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;

    let Struct(data_struct) = &input.data else {
        unimplemented!(); // Only for structs
    };

    let Named(fields) = &data_struct.fields else {
        unimplemented!(); // Only named fields
    };

    let mut generics = input.generics.clone();
    generics
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(T: jsonparser::ToJsonNode));

    let object_entries = fields.named.iter().map(|f| {
        let Some(name) = &f.ident else {
            unreachable!();
        };
        let str_name = name.to_string();

        quote! {
            (#str_name.to_owned(), self.#name.to_json_node())
        }
    });

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    quote! {
        impl #impl_generics jsonparser::ToJsonNode for #name #ty_generics #where_clause {
            fn to_json_node(&self) -> jsonparser::JsonNode {
                jsonparser::JsonNode::Object(
                    std::collections::HashMap::from(
                        [#(#object_entries),*]
                    )
                )
            }
        }
    }
    .into()
}

#[proc_macro_derive(FromJsonNode)]
pub fn derive_from_json_node(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;

    let Struct(data_struct) = &input.data else {
        unimplemented!(); // Only for structs
    };

    let Named(fields) = &data_struct.fields else {
        unimplemented!(); // Only named fields
    };

    let fields_count = fields.named.len();

    let mut generics = input.generics.clone();
    generics
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(T: jsonparser::FromJsonNode));

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    let object_fields = fields.named.iter().map(|f| {
        let Some(field_name) = &f.ident else {
            unreachable!();
        };

        let field_ty = &f.ty;
        let string_name = field_name.to_string();
        quote! {
            #field_name: <#field_ty as jsonparser::FromJsonNode>::from_json_node(
                map.remove(#string_name)
                    .ok_or(format!("Should have \"{}\" key!", #string_name))?
            )?
        }
    });

    quote! {
        impl #impl_generics jsonparser::FromJsonNode for #name #ty_generics #where_clause {
            fn from_json_node(node: jsonparser::JsonNode) -> Result<Self, String> {
                let jsonparser::JsonNode::Object(mut map) = node else {
                    return Err("Should be object!".to_owned());
                };

                if map.len() != #fields_count {
                    return Err(format!("Object should have {} keys!", #fields_count));
                }

                let obj = #name {
                    #(#object_fields),*
                };

                Ok(obj)
            }
        }
    }
    .into()
}
