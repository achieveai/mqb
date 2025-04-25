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
}

pub struct UnknownUnderlyingType;

pub fn render<KP: KeyPathNodeLike>(node: &KP) -> String {
    render_path(node, true)
}

fn render_path<KP: KeyPathNodeLike>(node: &KP, is_leaf: bool) -> String {
    if node.flatten() && !is_leaf {
        node.parent()
            .map(|parent| render_path(parent, false))
            .unwrap_or_default()
    } else {
        node.parent()
            .map(|parent| {
                let parent_path = render_path(parent, false);
                if parent_path.is_empty() {
                    node.key()
                } else {
                    format!("{}.{}", parent_path, node.key())
                }
            })
            .unwrap_or(node.key())
    }
}
