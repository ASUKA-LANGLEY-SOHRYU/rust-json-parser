use proc_macro::TokenStream;
use quote::quote;
use syn::{Attribute, Data::Struct, DeriveInput, Expr, Field, Fields::Named, LitStr, parse_macro_input};

#[proc_macro_derive(ToJsonNode, attributes(json_properties))]
/// Derives `jsonparser::ToJsonNode` for a struct with named fields.
///
/// Each field is converted to a JSON object property using its
/// `ToJsonNode` implementation. The `json_properties` field attribute can
/// rename a property with `name = "..."` or omit it with `ignore`.
///
/// # Example
///
/// ```ignore
/// #[derive(json_node_derive::ToJsonNode)]
/// struct User {
///     #[json_properties(name = "displayName")]
///     name: String,
///     #[json_properties(ignore)]
///     internal_id: u64,
/// }
/// ```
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

    let mut object_entries: Vec<proc_macro2::TokenStream> = vec![];

    for f in fields.named.iter() {
        let properties = match extract_properties(f) {
            Ok(p) => p,
            Err(error) => return error.to_compile_error().into(),
        };

        if !properties.ignore {
            let Some(field_name) = &f.ident else {
                unreachable!();
            };

            let str_name = properties.name.unwrap_or(field_name.to_string());

            object_entries.push(
                quote! {
                    (#str_name.to_owned(), self.#field_name.to_json_node())
                }
            );
        }
    }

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

#[proc_macro_derive(FromJsonNode, attributes(json_properties))]
/// Derives `jsonparser::FromJsonNode` for a struct with named fields.
///
/// Each field is read from the corresponding JSON object property and
/// converted using its `FromJsonNode` implementation. The
/// `json_properties` field attribute supports `name = "..."` to rename a
/// property and `default = expression` to use an expression when the
/// property is absent. A missing property without a default is an error.
///
/// # Example
///
/// ```ignore
/// #[derive(json_node_derive::FromJsonNode)]
/// struct User {
///     #[json_properties(name = "displayName")]
///     name: String,
///     #[json_properties(default = 0)]
///     score: u32,
/// }
/// ```
pub fn derive_from_json_node(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;

    let Struct(data_struct) = &input.data else {
        unimplemented!(); // Only for structs
    };

    let Named(fields) = &data_struct.fields else {
        unimplemented!(); // Only named fields
    };

    let mut object_fields: Vec<proc_macro2::TokenStream> = vec![];

    for f in fields.named.iter() {
        let properties = match extract_properties(f) {
            Ok(p) => p,
            Err(error) => return error.to_compile_error().into(),
        };

        let Some(field_name) = &f.ident else {
            unreachable!();
        };

        let field_ty = &f.ty;

        let str_name = properties.name.unwrap_or(field_name.to_string());

        let field_from_json = quote! {
            <#field_ty as jsonparser::FromJsonNode>::from_json_node(
                map.remove(#str_name)
                    .ok_or(format!("Should have \"{}\" key!", #str_name))?
            )?
        };

        if properties.ignore {

        }

        let field_value = match properties.default {
            Some(value) => { quote! {
                if map.contains_key(#str_name) { #field_from_json }
                else { #value }
            }},
            None => field_from_json
        };

        object_fields.push(quote! {
            #field_name: #field_value
        });
    }

    let mut generics = input.generics.clone();
    generics
        .make_where_clause()
        .predicates
        .push(syn::parse_quote!(T: jsonparser::FromJsonNode));

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    quote! {
        impl #impl_generics jsonparser::FromJsonNode for #name #ty_generics #where_clause {
            fn from_json_node(node: jsonparser::JsonNode) -> Result<Self, String> {
                let jsonparser::JsonNode::Object(mut map) = node else {
                    return Err("Should be object!".to_owned());
                };

                let obj = #name {
                    #(#object_fields),*
                };

                Ok(obj)
            }
        }
    }
    .into()
}

#[derive(Default, Debug)]
/// Parsed options from a field's `#[json_properties(...)]` attribute.
///
/// `ignore` excludes a field during serialization, `default` supplies a
/// value for a missing field during deserialization, and `name` overrides
/// the JSON property name. Attribute parsing is handled by
/// [`convert_to_properties`].
struct JsonProperties {
    ignore: bool,
    default: Option<Expr>,
    name: Option<String>,
}

fn extract_properties(field: &Field) -> syn::Result<JsonProperties> {
    for attr in &field.attrs {
        if attr.path().is_ident("json_properties") {
            return convert_to_properties(attr);
        }
    }

    Ok(JsonProperties::default())
}

fn convert_to_properties(attr: &Attribute) -> syn::Result<JsonProperties> {
    let mut properties = JsonProperties::default();
    
    attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("ignore") {
            properties.ignore = true;
            Ok(())
        } else if meta.path.is_ident("default") {
            let value: Expr = meta.value()?.parse()?;
            properties.default = Some(value);
            Ok(())
        } else if meta.path.is_ident("name") {
            let name: LitStr = meta.value()?.parse()?;
            properties.name = Some(name.value());
            Ok(())
        } else {
            Err(meta.error("Unexpected parameter"))
        }
    })?;

    Ok(properties)
}

