use serde::Serialize;
use xrf_game_definition::Definition;

use crate::projectile::projectile_engine::ProjectileEngine;
use crate::projectile::projectile_fuse::ProjectileFuse;
use crate::projectile::projectile_kind::ProjectileKind;

/// Flight of a thrown grenade, a launched round, a rocket or a bolt. The entity's explosion, if any, goes off at its
/// end.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ProjectileKind)]
pub struct ProjectileDefinition {
  /// Radius of the ball it collides as.
  #[field(above = 0, max = 2, unit = "metres")]
  pub radius: f32,
  /// Share of the world's gravity that pulls it.
  #[field(default = 1.0, min = 0, max = 100)]
  pub gravity_scale: f32,
  /// Share of its speed into a surface that it bounces back with.
  #[field(default = 0.3, min = 0, max = 1)]
  pub bounciness: f32,
  /// Friction coefficient, by which it slows along a surface and lies still on a slope.
  #[field(default = 0.5, min = 0)]
  pub friction: f32,
  /// Speed at which it tumbles end over end, or rolls about its flight when it points along it.
  #[field(default = 0.0, min = 0, unit = "degrees a second")]
  pub spin: f32,
  /// Whether it points along its flight, as a rocket does.
  #[field(default = false)]
  pub is_facing_flight: bool,
  /// Power of a blast's hit from which it goes off at once; without it, no blast sets it off.
  #[field(above = 0)]
  pub detonation_power: Option<f32>,
  /// What ends its flight. It has a time, a contact or both.
  pub fuse: ProjectileFuse,
  /// Engine that drives it; without it, it flies by its throw alone.
  pub engine: Option<ProjectileEngine>,
}
