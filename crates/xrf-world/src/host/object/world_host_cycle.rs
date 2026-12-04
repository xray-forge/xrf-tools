use std::sync::Arc;

use crate::host::object::world_object_key::WorldObjectKey;

/// A cycle a host plays on one of its animated objects, as `PlayCycle` names one: the motion, played on the partitions
/// its definition names, at a rate.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostCycle {
  pub key: WorldObjectKey,
  /// Motion by name, as the object's visual's libraries hold it; sharing one `Arc` per motion is cheap.
  pub motion: Arc<str>,
  /// Times the motion's own speed; zero holds it where it stands.
  pub rate: f32,
}
