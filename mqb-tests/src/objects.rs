use std::collections::HashMap;

use bson::oid::ObjectId;
use chrono::{DateTime, Utc};
use mqb_macro::KeyPathable;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

#[test]
/// ```rust,compile_fail
/// let value = "a".to_string();
/// let borrow = &value;
/// //let borrow_mut = &mut value; // commented out, so it should compile
/// println!("{borrow}");
/// ```
fn test_compile_error() {
    // This function is expected to cause a compile error
    // super::new_invalid_struct();
}

#[derive(Serialize, Deserialize, KeyPathable)]
#[serde(rename_all = "PascalCase")]
pub struct Person {
    #[serde(rename = "_id")]
    id: ObjectId,

    #[serde(with = "crate::object_id_as_hex_string")]
    profile_id: ObjectId,

    #[serde(with = "bson::serde_helpers::chrono_datetime_as_bson_datetime")]
    pub time: DateTime<Utc>,

    pub age: i32,

    pub attempts: HashMap<String, Vec<i32>>,

    pub address: Address,

    pub nickname: Option<String>,

    #[allow(dead_code)]
    #[serde(skip)]
    pub random: i32,
}

#[derive(Serialize, Deserialize, KeyPathable)]
#[serde(rename_all = "PascalCase")]
pub struct Address {
    city: String,
    street: String,
    kind: AddressKind,
}

#[derive(Serialize_repr, Deserialize_repr, KeyPathable, PartialEq)]
#[repr(u8)]
pub enum AddressKind {
    Home = 0,
    Work = 1,
}
