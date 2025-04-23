use convert_case::{Case, Casing};
use quote::quote;
use syn::{
    punctuated::Punctuated, spanned::Spanned, token::Comma, Attribute, Data,
    DataStruct, DeriveInput, Expr, Fields, Lit, Meta,
};

use crate::field_info::FieldInfo;

pub fn get_field_infos(input: &DeriveInput) -> syn::Result<Vec<FieldInfo>> {
    let rename_covention = {
        let mut rv = Ok(SerdeFieldRenameCaseConvention::FieldSpecific);

        for attr in &input.attrs {
            if !attr.path().is_ident("serde") || attr.path().segments.len() != 1
            {
                continue;
            }

            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("rename_all") {
                    let v = meta.value()?;
                    let t: syn::LitStr = v.parse()?;
                    rv = match t.value().as_str() {
                        "PascalCase" => {
                            Ok(SerdeFieldRenameCaseConvention::PascalCase)
                        }
                        "SCREAMING_SNAKE_CASE" => Ok(
                            SerdeFieldRenameCaseConvention::ScreamingSnakeCase,
                        ),
                        "camelCase" => {
                            Ok(SerdeFieldRenameCaseConvention::CamelCase)
                        }
                        rename_convention => Err(syn::Error::new(
                            attr.span(),
                            format!(
                                "Unsupported serde field rename convention {}",
                                rename_convention
                            ),
                        )),
                    }
                }

                Ok(())
            })
            .unwrap();
        }

        rv
    }?;

    let fields = match &input.data {
        Data::Struct(DataStruct {
            fields: Fields::Named(fields),
            ..
        }) => &fields.named,
        _ => {
            return Err(syn::Error::new(
                input.span(),
                "Expected a struct with named fields at this point.",
            ))
        }
    };

    fields
        .iter()
        .map(|field| process_field(field, rename_covention))
        .collect()
}

fn process_field(
    field: &syn::Field,
    struct_rename_convention: SerdeFieldRenameCaseConvention,
) -> syn::Result<FieldInfo> {
    let field_ident = field.ident.clone().unwrap();
    let field_ty = field.ty.clone();

    let serde_attributes = extract_serde_attributes_for_field(field);

    let underlying_field_name = {
        let ident = field.ident.clone().unwrap();

        let mut underlying_name = match struct_rename_convention {
            SerdeFieldRenameCaseConvention::PascalCase => {
                ident.to_string().to_case(Case::Pascal)
            }
            SerdeFieldRenameCaseConvention::ScreamingSnakeCase => {
                ident.to_string().to_case(Case::ScreamingSnake)
            }
            SerdeFieldRenameCaseConvention::CamelCase => {
                ident.to_string().to_case(Case::Camel)
            }
            SerdeFieldRenameCaseConvention::FieldSpecific => ident.to_string(),
        };

        for attr in &serde_attributes {
            let AttributePayload::KeyValue { key, value } = attr else {
                continue;
            };

            if key == "rename" {
                match value {
                    Lit::Str(lit_str) => underlying_name = lit_str.value(),
                    _ => panic!("Expected string value in rename"),
                };
            }
        }

        underlying_name
    };

    let serialize_with = {
        let mut serialize_with: std::option::Option<String> = None;

        for attr in &serde_attributes {
            let AttributePayload::KeyValue { key, value } = attr else {
                continue;
            };

            if key == "serialize_with" {
                match value {
                    Lit::Str(lit_str) => serialize_with = Some(lit_str.value()),
                    _ => panic!("Expected string value in rename"),
                };
            } else if key == "with" {
                match value {
                    Lit::Str(lit_str) => {
                        serialize_with =
                            Some(format!("{}::serialize", lit_str.value()))
                    }
                    _ => panic!("Expected string value in rename"),
                };
            }
        }

        serialize_with
    };

    let underlying_ty = {
        match &serialize_with {
            None => field.ty.clone(),
            Some(serialize_with) => match serialize_with.as_str() {
                "bson::serde_helpers::chrono_datetime_as_bson_datetime::serialize" => {
                    syn::parse_str::<syn::Type>("bson::DateTime").unwrap()
                }
                _ => syn::parse_str::<syn::Type>(
                    "mqb_core::kp::UnknownUnderlyingType",
                )
                .unwrap(),
            },
        }
    };

    let associated_serializer = {
        if let Some(f) = serialize_with {
            let path = syn::parse_str::<syn::Path>(&f).unwrap();
            Some(quote! {
                {
                    |v| #path(v, bson::Serializer::new())
                }
            })
        } else {
            None
        }
    };

    let skip = {
        let mut skip = false;
        for attr in &serde_attributes {
            skip |= matches!(attr, AttributePayload::Flag(flag) if flag == "skip" || flag == "skip_serializing");
        }

        skip
    };

    let flatten = {
        let mut flatten = false;
        for attr in &serde_attributes {
            flatten |= matches!(attr, AttributePayload::Flag(flag) if flag == "flatten");
        }

        flatten
    };

    Ok(FieldInfo::new(
        field_ident,
        field_ty.clone(),
        underlying_field_name,
        underlying_ty,
        skip,
        flatten,
        associated_serializer,
    ))
}

fn extract_serde_attributes_for_field(
    field: &syn::Field,
) -> Vec<AttributePayload> {
    let mut attributes = vec![];
    for attr in &field.attrs {
        attributes.append(&mut parse_serde_attrs(attr).unwrap());
    }

    attributes
}

#[derive(Clone)]
enum AttributePayload {
    #[allow(dead_code)]
    Flag(String),
    KeyValue {
        key: String,
        value: Lit,
    },
    #[allow(dead_code)]
    Nested {
        key: String,
        value: Vec<Self>,
    },
}

#[derive(Clone, Copy)]
enum SerdeFieldRenameCaseConvention {
    CamelCase,
    FieldSpecific,
    PascalCase,
    ScreamingSnakeCase,
}

fn parse_serde_attrs(attr: &Attribute) -> syn::Result<Vec<AttributePayload>> {
    let mut results = Vec::new();

    let nested =
        attr.parse_args_with(Punctuated::<Meta, Comma>::parse_terminated)?;

    for nested_meta in nested {
        process_meta(&nested_meta, &mut results);
    }

    Ok(results)
}

fn process_meta(meta: &Meta, all_attributes: &mut Vec<AttributePayload>) {
    match meta {
        Meta::NameValue(name_value) => {
            let key = name_value
                .path
                .get_ident()
                .expect("Expected a name in name-value pair.")
                .to_string();

            let value = match &name_value.value {
                Expr::Lit(lit_str) => lit_str.lit.clone(),
                _ => {
                    panic!("Expected a literal value in name-value pair")
                }
            };

            all_attributes.push(AttributePayload::KeyValue { key, value });
        }
        Meta::Path(path) => all_attributes.push(AttributePayload::Flag(
            path.get_ident().expect("Expected single ident").to_string(),
        )),
        Meta::List(list) => {
            let nested = list
                .parse_args_with(Punctuated::<Meta, Comma>::parse_terminated)
                .unwrap();

            let key = meta.path().get_ident().unwrap().to_string();
            let mut v = Vec::new();

            for meta in &nested {
                process_meta(meta, &mut v);
            }

            all_attributes.push(AttributePayload::Nested { key, value: v });
        }
    }
}
