mod terminal_key_path_node;

pub use terminal_key_path_node::*;

mod hashmap_key_path_node;
pub use hashmap_key_path_node::*;

pub type SerializeFn<T> = fn(&T) -> bson::ser::Result<bson::Bson>;

pub trait KeyPathable {
    type KeyPathNode<Parent: KeyPathNodeLike, UnderlyingType>: KeyPathNodeLike<
        ParentNodeTy = Parent,
    >;
}

pub trait KeyPathableAsRoot: KeyPathable + Sized {
    type RootKeyPathNode: KeyPathNodeLike<Origin = Self>;

    fn kp() -> Self::RootKeyPathNode;
}

pub trait KeyPathNodeLike: Clone {
    type Origin;
    type Current;
    type ParentNodeTy: KeyPathNodeLike;
    type UnderlyingType;

    fn instance(
        key: &'static str,
        serializer: SerializeFn<Self::Current>,
        flatten: bool,
        parent: Option<Self::ParentNodeTy>,
    ) -> Self;

    fn key(&self) -> String;
    fn parent(&self) -> Option<&Self::ParentNodeTy>;
    fn flatten(&self) -> bool;
    fn serializer(&self) -> SerializeFn<Self::Current>;

    fn render_path(&self) -> String {
        if self.flatten() {
            self.parent()
                .map(|parent| parent.render_path())
                .unwrap_or_default()
        } else {
            self.parent()
                .map(|parent| {
                    let parent_path = parent.render_path();
                    if parent_path.is_empty() {
                        self.key()
                    } else {
                        format!("{}.{}", parent_path, self.key())
                    }
                })
                .unwrap_or(self.key())
        }
    }
}

pub fn render<KP: KeyPathNodeLike>(node: &KP) -> String {
    node.render_path()
}

pub struct UnknownUnderlyingType;
