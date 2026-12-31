use std::sync::Arc;

use xrf_math::glam::Vec3;

use crate::host::object::world_effect_key::WorldEffectKey;
use crate::host::object::world_host_anchor::WorldHostAnchor;

/// Particle effect that lasts while its host lists it, such as the trail of a rocket.
///
/// It moves with its anchor. Once it is no longer listed it gives no new particles, and the living ones die out.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostSustainedEffect {
  pub key: WorldEffectKey,
  pub anchor: WorldHostAnchor,
  /// Effect or group in `particles.xr`.
  pub particles: Arc<str>,
  /// Velocity that new particles inherit, in metres a second and renderer space.
  pub velocity: Vec3,
}
