use serde::Serialize;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::projectile::projectile_engine::ProjectileEngine;
use crate::projectile::projectile_fuse::ProjectileFuse;
use crate::projectile::projectile_kind::ProjectileKind;
use crate::projectile::projectile_trail::ProjectileTrail;

/// Flight of a thrown grenade, a launched round, a rocket or a bolt. The entity's explosion, if any, goes off at its
/// end.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ProjectileKind)]
pub struct ProjectileDefinition {
  /// Model it flies as, under `models` or X-Ray's `meshes`. Without it, it flies as its item looks.
  pub visual: Option<String>,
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
  /// Trail it takes with it over its whole flight; without it, none.
  pub trail: Option<ProjectileTrail>,
  /// Fuse that ends its flight. It has a time, a contact or both.
  pub fuse: ProjectileFuse,
  /// Engine that drives it; without it, it flies by its throw alone.
  pub engine: Option<ProjectileEngine>,
}

impl ProjectileDefinition {
  /// Returns the unit direction in which it leaves at `speed` metres a second to pass through `offset` from its start,
  /// by the lower of the two arcs that do.
  ///
  /// Returns `None` for a point out of its reach, and with an engine, whose flight is no arc.
  pub fn find_launch_direction(&self, offset: Vec3, speed: f32) -> Option<Vec3> {
    if self.engine.is_some() {
      return None;
    }

    // Where `offset = velocity * t + gravity * t^2 / 2` and the velocity is as long as the speed, `t^2` solves
    // `|gravity|^2 / 4 * (t^2)^2 - (offset . gravity + speed^2) * t^2 + |offset|^2 = 0`.
    let gravity: Vec3 = PhysicsWorld::GRAVITY * self.gravity_scale;
    let middle: f32 = offset.dot(gravity) + speed * speed;
    let inner: f32 = middle * middle - gravity.length_squared() * offset.length_squared();

    if middle <= 0.0 || inner < 0.0 {
      return None;
    }

    // The smaller root, in the form that also holds without gravity.
    let time: f32 = (2.0 * offset.length_squared() / (middle + inner.sqrt())).sqrt();

    (offset / time - gravity * (0.5 * time)).try_normalize()
  }
}
