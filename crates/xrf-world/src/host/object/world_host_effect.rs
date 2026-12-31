use std::sync::Arc;

use crate::host::object::world_host_anchor::WorldHostAnchor;

/// Particle effect started once, such as the flame or smoke of a shot, or an explosion. Its emitter leaves the scene
/// once its particles have died.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostEffect {
  pub anchor: WorldHostAnchor,
  /// Effect or group in `particles.xr`.
  pub particles: Arc<str>,
  /// Whether the effect follows its anchor, as a weapon's flame does (`UpdateFlameParticles`), or stays where it
  /// started, as its smoke does.
  pub is_following: bool,
}
