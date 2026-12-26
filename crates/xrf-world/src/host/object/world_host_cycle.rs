use std::sync::Arc;

use crate::host::object::world_object_key::WorldObjectKey;

/// Motion cycle a host plays on an animated object, as `PlayCycle` does, on the partitions the motion's definition
/// names.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostCycle {
  pub key: WorldObjectKey,
  /// Motion name in the libraries of the object's visual; sharing one `Arc` per motion is cheap.
  pub motion: Arc<str>,
  /// Motion played instead when the visual lacks the first, as a hud item plays its `idle`.
  pub fallback: Option<Arc<str>>,
  /// Multiplier on the motion's own speed; zero holds it in place.
  pub rate: f32,
  /// Start number of the motion. A value other than the last one restarts it, as for repeated shots; a cycle that only
  /// loops keeps one value.
  pub play: u64,
}
