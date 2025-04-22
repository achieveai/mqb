use derive_getters::Getters;
use derive_new::new;
use proc_macro2::TokenStream;
use syn::{Ident, Type};

#[derive(new, Getters)]
pub struct FieldInfo {
    field_ident: Ident,
    field_ty: Type,
    underlying_field_name: String,
    underlying_ty: Type,
    skip: bool,
    flatten: bool,
    associated_serializer: Option<TokenStream>,
}
