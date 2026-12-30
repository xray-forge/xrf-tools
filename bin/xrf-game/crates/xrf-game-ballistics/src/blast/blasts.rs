use xrf_error::XrfResult;
use xrf_game_contract::{DamageTypeId, Hit};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::blast::blast::Blast;
use crate::blast::blast_context::BlastContext;
use crate::blast::blast_definition::BlastDefinition;
use crate::blast::blast_target::BlastTarget;
use crate::config::bullet_materials::BulletMaterials;

/// Blast waves as `CExplosive` makes them: every body in reach is hit at once and thrown away and up.
///
/// A hit weakens with distance and with the level's faces between. Bodies shelter nothing behind them.
#[derive(Clone, Copy, Debug)]
pub struct Blasts;

impl Blasts {
  /// Factor by which a blast is weaker at its radius than at its centre (`exp_dist_extinction_factor`).
  const EDGE_FALLOFF: f32 = 3.0;

  /// Factor on a definition's impulse.
  ///
  /// X-Ray's impulses, which move only the actor among the living, knock a man down only so near that the blast kills
  /// him. Doubled, a grenade also knocks down some it leaves alive.
  const IMPULSE_SCALE: f32 = 2.0;

  /// Height in metres over its place at which a blast goes off, clear of the ground (`CExplosive::ExplodeParams`).
  const LIFT: f32 = 0.1;

  /// Least share of a blast that still hits.
  const LEAST_SHARE: f32 = 0.01;

  /// Sets off every blast of the context in order and writes a hit for each body reached.
  ///
  /// # Errors
  ///
  /// Returns an error when a blast is out of the physics world's range.
  pub fn step(
    BlastContext {
      definitions,
      damage_types,
      materials,
      blasts,
      physics,
      targets,
      hits,
    }: BlastContext<'_>,
  ) -> XrfResult<()> {
    for Blast {
      entity,
      position,
      owner,
    } in blasts.drain(..)
    {
      let Some(blast) = definitions.get(&entity) else {
        log::warn!("Nothing of the entity {entity} explodes, so its blast at {position} is dropped");

        continue;
      };
      // A load refuses a blast of an undeclared type.
      let Some(damage_type): Option<DamageTypeId> = damage_types.find(blast.damage_type.get_name()) else {
        continue;
      };
      let source: Vec3 = position + Vec3::Y * Self::LIFT;
      let reached: usize = hits.len();

      for target in targets {
        let share: f32 = Self::find_share(physics, materials, blast, source, target)?;

        if share < Self::LEAST_SHARE {
          continue;
        }

        let away: Vec3 = (target.get_center() - source).normalize_or(Vec3::Y);

        hits.push(Hit {
          target: target.object,
          owner,
          weapon: None,
          bone: None,
          damage_type,
          power: blast.power * share,
          armor_piercing: 0.0,
          direction: (away + Vec3::Y * blast.up_throw).normalize_or(Vec3::Y),
          impulse: blast.impulse * Self::IMPULSE_SCALE * share,
        });
      }

      log::debug!(
        "{entity} exploded at {position}, reaching {} bodies",
        hits.len() - reached
      );
    }

    Ok(())
  }

  /// Returns the share of the blast at `source` that reaches `target`, a little over 1 at most and 0 out of reach.
  ///
  /// The share is the mean over the traced points (`CExplosive::ExplosionEffect`).
  fn find_share(
    physics: &PhysicsWorld,
    materials: &BulletMaterials,
    blast: &BlastDefinition,
    source: Vec3,
    target: &BlastTarget,
  ) -> XrfResult<f32> {
    if target.contains(source) {
      return Ok(1.0);
    }

    if target.get_center().distance(source) > blast.radius + target.height / 2.0 {
      return Ok(0.0);
    }

    let points: [Vec3; 5] = target.find_points(source);
    let mut share: f32 = 0.0;

    for point in points {
      let ray: Vec3 = point - source;
      let falloff: f32 =
        blast.radius.powi(2) / (ray.length_squared() * (Self::EDGE_FALLOFF - 1.0) + blast.radius.powi(2));

      share += falloff
        * target.get_shown_share(ray.normalize_or(Vec3::X))
        * Self::find_passed_share(physics, materials, source, ray)?;
    }

    Ok(share / points.len() as f32)
  }

  /// Returns the share of a blast the level's faces let through along `ray` from `source`, by their materials' shoot
  /// factors (`CExplosive::TestPassEffect`).
  fn find_passed_share(physics: &PhysicsWorld, materials: &BulletMaterials, source: Vec3, ray: Vec3) -> XrfResult<f32> {
    Ok(
      physics
        .cast_level_ray(source, ray)?
        .iter()
        // Only front faces count, so a wall of two faces counts once.
        .filter(|face| face.normal.dot(ray) < 0.0)
        .map(|face| (1.0 - materials.get(face.material).shoot_factor).max(0.0))
        .product(),
    )
  }
}
