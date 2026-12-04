use std::sync::Arc;

use crate::host::object::world_object_key::WorldObjectKey;

/// A bone of another hosted object that one object hangs from, as X-Ray hangs a hud item from its hands' anchor bone:
/// the attached object's transform is then from that bone, and it follows the bone as the parent's cycles pose it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldHostAttachment {
  pub parent: WorldObjectKey,
  /// Bone by name, as the parent's visual names it, matched without case.
  pub bone: Arc<str>,
  /// Whether its own root bone stands at its place whatever its motions key there, as X-Ray overwrites a hud item's
  /// root with the identity: every bone below follows the root's place, not its motion.
  pub is_root_locked: bool,
}
