use std::{collections::HashMap, marker::PhantomData};

use super::{KeyPathNodeLike, KeyPathable, SerializeFn};

pub struct HashMapKeyPathNode<Parent: KeyPathNodeLike, V, UnderlyingType> {
    key: &'static str,
    parent: Option<Parent>,
    serializer: SerializeFn<HashMap<String, V>>,
    marker: PhantomData<UnderlyingType>,
}

impl<Parent: KeyPathNodeLike, V, UnderlyingType> Clone
    for HashMapKeyPathNode<Parent, V, UnderlyingType>
{
    fn clone(&self) -> Self {
        Self {
            key: self.key,
            parent: self.parent.clone(),
            serializer: self.serializer,
            marker: PhantomData,
        }
    }
}

pub struct HashMapValueKeyPathNode<Parent: KeyPathNodeLike, V> {
    key: String,
    parent: Option<Parent>,
    marker: PhantomData<V>,
}

impl<Parent: KeyPathNodeLike, V>
    HashMapKeyPathNode<Parent, V, HashMap<String, V>>
{
    pub fn key(self, key: String) -> HashMapValueKeyPathNode<Self, V> {
        HashMapValueKeyPathNode {
            key,
            parent: Some(self.clone()),
            marker: PhantomData,
        }
    }
}

impl<V> KeyPathable for HashMap<String, V> {
    type KeyPathNode<Parent: KeyPathNodeLike, UnderlyingType> =
        HashMapKeyPathNode<Parent, V, UnderlyingType>;
}

impl<Parent: KeyPathNodeLike, V, UnderlyingType> KeyPathNodeLike
    for HashMapKeyPathNode<Parent, V, UnderlyingType>
{
    type Origin = Parent::Origin;
    type Current = HashMap<String, V>;
    type ParentNodeTy = Parent;
    type UnderlyingType = UnderlyingType;

    fn instance(
        key: &'static str,
        serializer: SerializeFn<Self::Current>,
        _flatten: bool,
        parent: Option<Self::ParentNodeTy>,
    ) -> Self {
        HashMapKeyPathNode {
            key,
            parent,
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
        false
    }

    fn serializer(&self) -> SerializeFn<Self::Current> {
        self.serializer
    }
}

impl<Parent: KeyPathNodeLike, V> KeyPathNodeLike
    for HashMapValueKeyPathNode<Parent, V>
where
    V: serde::Serialize,
{
    type Origin = Parent::Origin;
    type Current = V;
    type ParentNodeTy = Parent;

    type UnderlyingType = V;

    fn instance(
        _key: &'static str,
        _serializer: SerializeFn<Self::Current>,
        _flatten: bool,
        _parent: Option<Self::ParentNodeTy>,
    ) -> Self {
        unimplemented!()
    }

    fn key(&self) -> String {
        self.key.to_owned()
    }

    fn parent(&self) -> Option<&Self::ParentNodeTy> {
        self.parent.as_ref()
    }

    fn flatten(&self) -> bool {
        false
    }

    fn serializer(&self) -> SerializeFn<Self::Current> {
        bson::to_bson
    }
}

impl<Parent: KeyPathNodeLike, V> Clone for HashMapValueKeyPathNode<Parent, V> {
    fn clone(&self) -> Self {
        Self {
            key: self.key.clone(),
            parent: self.parent.clone(),
            marker: PhantomData,
        }
    }
}
