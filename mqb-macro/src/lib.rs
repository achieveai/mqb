use proc_macro2::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DataStruct, DeriveInput, Fields};

mod field_info;
mod serde_utils;

#[proc_macro_derive(KeyPathable)]
pub fn derive_keypathable(
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    expand_derive_keypathable(input).into()
}

fn expand_derive_keypathable(input: DeriveInput) -> TokenStream {
    // 1. Generate a new KeyPathNode struct for the input struct.
    //    - impl methods for each of the input struct's fields.
    // 2. impl KeyPathNodeLike for the constructed struct (method to return an instance of the struct)
    // 3. impl KeyPathable for the input struct, associating it with the generated KeyPathNode struct.

    match &input.data {
        Data::Struct(DataStruct {
            fields: Fields::Unit | Fields::Unnamed(_),
            ..
        })
        | Data::Enum(_) => return derive_leaf_keypathable(input),
        _ => {}
    };

    // All fields of the input struct except those which should be skipped
    let field_infos: Vec<_> = serde_utils::get_field_infos(&input)
        .unwrap()
        .into_iter()
        .filter(|fi| !fi.skip())
        .collect();

    let field_name: Vec<_> =
        field_infos.iter().map(|fi| fi.field_ident()).collect();

    let field_flatten: Vec<_> =
        field_infos.iter().map(|fi| *fi.flatten()).collect();

    let underlying_field_name: Vec<_> = field_infos
        .iter()
        .map(|fi| fi.underlying_field_name().clone())
        .collect();

    let field_type: Vec<_> =
        field_infos.iter().map(|fi| fi.field_ty()).collect();

    let field_underlying_type: Vec<_> =
        field_infos.iter().map(|fi| fi.underlying_ty()).collect();

    let field_serializer: Vec<_> = field_infos
        .iter()
        .map(|fi| {
            fi.associated_serializer().clone().unwrap_or(quote! {
                bson::to_bson
            })
        })
        .collect();

    let struct_name = &input.ident;

    let key_path_node_name = syn::Ident::new(
        &format!("{}KeyPathNode", struct_name),
        proc_macro2::Span::call_site(),
    );

    let key_path_root_node_name = syn::Ident::new(
        &format!("{}KeyPathRootNode", struct_name),
        proc_macro2::Span::call_site(),
    );

    quote! {
        pub struct #key_path_node_name<Parent, UnderlyingType = #struct_name> where Parent: mqb_core::kp::KeyPathNodeLike {
            key: &'static str,
            parent: Option<Parent>,
            serializer: mqb_core::kp::SerializeFn<#struct_name>,
            flatten: bool,
            marker: std::marker::PhantomData<UnderlyingType>,
        }

        impl<Parent: mqb_core::kp::KeyPathNodeLike, UnderlyingType> Clone for #key_path_node_name<Parent, UnderlyingType> {
            fn clone(&self) -> Self {
                #key_path_node_name {
                    key: self.key,
                    parent: self.parent.clone(),
                    serializer: self.serializer,
                    flatten: self.flatten,
                    marker: std::marker::PhantomData,
                }
            }
        }

        impl<Parent: mqb_core::kp::KeyPathNodeLike, UnderlyingType> mqb_core::kp::KeyPathNodeLike  for #key_path_node_name<Parent, UnderlyingType> {
            type Origin = Parent::Origin;
            type Current = #struct_name;
            type ParentNodeTy = Parent;
            type UnderlyingType = UnderlyingType;

            fn instance(
                key: &'static str,
                serializer: mqb_core::kp::SerializeFn<Self::Current>,
                flatten: bool,
                parent: Option<Self::ParentNodeTy>) -> Self {
                #key_path_node_name {
                    key,
                    parent,
                    serializer,
                    flatten,
                    marker: std::marker::PhantomData,
                }
            }

            fn key(&self) -> String {
                self.key.to_owned()
            }

            fn parent(&self) -> Option<&Self::ParentNodeTy> {
                self.parent.as_ref()
            }

            fn flatten(&self) -> bool {
                self.flatten
            }

            fn serializer(&self) -> mqb_core::kp::SerializeFn<Self::Current> {
                self.serializer
            }
        }

        impl mqb_core::kp::KeyPathable for #struct_name {
            type KeyPathNode<Parent: mqb_core::kp::KeyPathNodeLike, UnderlyingType> = #key_path_node_name<Parent, UnderlyingType>;
        }

        #[derive(Copy, Clone)]
        pub struct #key_path_root_node_name;

        impl mqb_core::kp::KeyPathNodeLike for #key_path_root_node_name {
            type Origin = #struct_name;
            type Current = #struct_name;

            type ParentNodeTy = #key_path_root_node_name;
            type UnderlyingType = #struct_name;

            fn instance(
                _key: &'static str,
                _serializer: mqb_core::kp::SerializeFn<Self::Current>,
                _flatten: bool,
                _parent: Option<Self::ParentNodeTy>) -> Self {
                unimplemented!()
            }

            fn key(&self) -> String {
                unimplemented!()
            }

            fn parent(&self) -> Option<&Self::ParentNodeTy> {
                unimplemented!()
            }

            fn flatten(&self) -> bool {
                unimplemented!()
            }

            fn serializer(&self) -> mqb_core::kp::SerializeFn<Self::Current> {
                unimplemented!()
            }
        }

        impl mqb_core::kp::KeyPathableAsRoot for #struct_name {
            type RootKeyPathNode = #key_path_root_node_name;

            fn kp() -> #key_path_root_node_name {
                #key_path_root_node_name
            }
        }

        impl<Parent: mqb_core::kp::KeyPathNodeLike> #key_path_node_name<Parent, #struct_name> {
            #(
                pub fn #field_name(self) -> <#field_type as mqb_core::kp::KeyPathable>::KeyPathNode<Self, #field_underlying_type> {
                    use mqb_core::kp::*;
                    <#field_type as mqb_core::kp::KeyPathable>::KeyPathNode::<Self, #field_underlying_type>::instance(#underlying_field_name, #field_serializer, #field_flatten, Some(self))
                }
            )*
        }

        impl #key_path_root_node_name {
            #(
                pub fn #field_name(self) -> <#field_type as mqb_core::kp::KeyPathable>::KeyPathNode<Self, #field_underlying_type> {
                    use mqb_core::kp::*;
                    <#field_type as mqb_core::kp::KeyPathable>::KeyPathNode::<Self, #field_underlying_type>::instance(#underlying_field_name, #field_serializer, #field_flatten, None)
                }
            )*
        }
    }
}

fn derive_leaf_keypathable(input: DeriveInput) -> TokenStream {
    let item_name = match input.data {
        Data::Struct(_) => input.ident,
        Data::Enum(_) => input.ident,
        _ => panic!("expected a struct or enum"),
    };

    quote! {
        impl mqb_core::kp::KeyPathable for #item_name {
            type KeyPathNode<Parent: mqb_core::kp::KeyPathNodeLike, UnderlyingType> = mqb_core::kp::TerminalKeyPathNode<Parent, UnderlyingType>;
        }
    }
}
