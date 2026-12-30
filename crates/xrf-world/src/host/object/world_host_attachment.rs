use std::sync::Arc;

use crate::host::object::world_object_key::WorldObjectKey;

/// Bone of another hosted object that an object is attached to, as X-Ray attaches a hud item to the anchor bone of its
/// hands.
///
/// The attached object's transform is relative to that bone and follows it as the parent is posed. The object is lit as
/// its parent, and is drawn only once the parent stands and its skeleton is read. The parent needs a skeleton with the
/// bone, so its model is [`crate::WorldObjectModel::is_animated`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldHostAttachment {
  pub parent: WorldObjectKey,
  /// Bone name in the parent's visual, case-insensitive.
  pub bone: Arc<str>,
  /// Whether the object's root bone ignores its motions, as X-Ray overwrites a hud item's root with the identity. Bones
  /// below then follow the root's fixed place.
  pub is_root_locked: bool,
}
