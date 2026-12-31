use xrf_error::XrfResult;
use xrf_game_contract::{DamageTypeId, Hit};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::config::bullet_materials::BulletMaterials;
use crate::explosion::blast_target::BlastTarget;
use crate::explosion::explosion::Explosion;
use crate::explosion::explosion_blast::ExplosionBlast;
use crate::explosion::explosion_context::ExplosionContext;
use crate::explosion::explosions::Explosions;

impl Explosions {
  /// Factor by which a blast is weaker at its radius than at its centre (`exp_dist_extinction_factor`).
  const EDGE_FALLOFF: f32 = 3.0;

  /// Factor on a definition's impulse.
  ///
  /// X-Ray's impulses, which move only the actor among the living, knock a man down only so near that the blast kills
  /// him. Doubled, a grenade also knocks down some it leaves alive.
  const IMPULSE_SCALE: f32 = 2.0;

  /// Least share of a blast that still hits.
  const LEAST_SHARE: f32 = 0.01;

  /// Writes the hits of the `blast` of `explosion` from `source` on every body in reach, thrown away and up, and
  /// returns how many it reached.
  ///
  /// A hit weakens with distance and with the level's faces between. Bodies shelter nothing behind them.
  pub(crate) fn blast(
    blast: &ExplosionBlast,
    explosion: &Explosion,
    source: Vec3,
    context: &mut ExplosionContext<'_>,
  ) -> XrfResult<usize> {
    // A load refuses a blast of an undeclared type.
    let Some(damage_type): Option<DamageTypeId> = context.damage_types.find(blast.damage_type.get_name()) else {
      return Ok(0);
    };
    let before: usize = context.hits.len();

    for target in context.targets {
      let share: f32 = Self::find_share(context.physics, context.materials, blast, source, target)?;

      if share < Self::LEAST_SHARE {
        continue;
      }

      let away: Vec3 = (target.get_center() - source).normalize_or(Vec3::Y);

      context.hits.push(Hit {
        target: target.object,
        owner: explosion.owner,
        weapon: None,
        bone: None,
        damage_type,
        power: blast.power * share,
        armor_piercing: 0.0,
        direction: (away + Vec3::Y * blast.up_throw).normalize_or(Vec3::Y),
        impulse: blast.impulse * Self::IMPULSE_SCALE * share,
      });
    }

    Ok(context.hits.len() - before)
  }

  /// Returns the share of the blast at `source` that reaches `target`, a little over 1 at most and 0 out of reach.
  ///
  /// The share is the mean over the traced points (`CExplosive::ExplosionEffect`).
  fn find_share(
    physics: &PhysicsWorld,
    materials: &BulletMaterials,
    blast: &ExplosionBlast,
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
