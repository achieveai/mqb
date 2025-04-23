use std::marker::PhantomData;

use super::{KeyPathNodeLike, KeyPathable, SerializeFn};

pub struct TerminalKeyPathNode<Parent, T, UnderlyingType = T>
where
    Parent: KeyPathNodeLike,
{
    key: &'static str,
    parent: Option<Parent>,
    flatten: bool,
    serializer: SerializeFn<T>,
    marker: PhantomData<UnderlyingType>,
}

impl<Parent: KeyPathNodeLike, T, UnderlyingType> Clone
    for TerminalKeyPathNode<Parent, T, UnderlyingType>
{
    fn clone(&self) -> Self {
        Self {
            key: self.key,
            parent: self.parent.clone(),
            flatten: self.flatten,
            serializer: self.serializer,
            marker: self.marker,
        }
    }
}

impl<Parent: KeyPathNodeLike, T, UnderlyingType> KeyPathNodeLike
    for TerminalKeyPathNode<Parent, T, UnderlyingType>
{
    type Origin = Parent::Origin;
    type Current = T;
    type ParentNodeTy = Parent;
    type UnderlyingType = UnderlyingType;

    fn instance(
        key: &'static str,
        serializer: SerializeFn<Self::Current>,
        flatten: bool,
        parent: Option<Self::ParentNodeTy>,
    ) -> Self {
        TerminalKeyPathNode {
            key,
            parent,
            flatten,
            serializer,
            marker: PhantomData,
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

    fn serializer(&self) -> SerializeFn<Self::Current> {
        self.serializer
    }
}

macro_rules! impl_key_pathable {
    ($($t:ty),*) => {
        $(
            impl KeyPathable for $t {
                type KeyPathNode<Parent: KeyPathNodeLike, UnderlyingType> = TerminalKeyPathNode<Parent, $t, UnderlyingType>;
            }
        )*
    };
}

impl_key_pathable!(String, i32, i64, f32, f64, bool, bson::oid::ObjectId);

#[cfg(feature = "chrono")]
impl_key_pathable!(chrono::DateTime<chrono::Utc>);

#[cfg(feature = "uuid")]
impl_key_pathable!(uuid::Uuid);

impl<T> KeyPathable for Option<T> {
    type KeyPathNode<Parent: KeyPathNodeLike, UnderlyingType> =
        TerminalKeyPathNode<Parent, Option<T>, UnderlyingType>;
}

impl<T> KeyPathable for Vec<T> {
    type KeyPathNode<Parent: KeyPathNodeLike, UnderlyingType> =
        TerminalKeyPathNode<Parent, Vec<T>, UnderlyingType>;
}
