use xrf_error::XrfResult;
use xrf_game_contract::Hit;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::blast::blast::Blast;
use crate::blast::blast_config::BlastConfig;
use crate::blast::blast_context::BlastContext;
use crate::blast::blast_target::BlastTarget;
use crate::config::bullet_materials::BulletMaterials;

/// Sets blasts off as `CExplosive` does its wave: every body in reach is hit at once, less the farther it is and the
/// more of the level stands between, and is thrown away and up. Bodies shelter nothing behind them.
#[derive(Clone, Copy, Debug)]
pub struct Blasts;

impl Blasts {
  /// How much weaker a blast is at its radius than at its centre (`exp_dist_extinction_factor`).
  const EDGE_FALLOFF: f32 = 3.0;

  /// Times its section's impulse a blast throws by. X-Ray's impulses, which of the living move its actor alone, knock a
  /// man down only so near that the blast kills him; twice as hard, a grenade fells those it leaves alive.
  const IMPULSE_SCALE: f32 = 2.0;

  /// Metres over its place a blast goes off at, clear of the ground it lies on (`CExplosive::ExplodeParams`).
  const LIFT: f32 = 0.1;

  /// Share of a blast under which what stands between let none through.
  const LEAST_SHARE: f32 = 0.01;

  /// Sets off every blast of the context, in order, and tells the hits of the bodies each reaches.
  ///
  /// # Errors
  ///
  /// Returns an error when a blast is out of the physics world's range.
  pub fn step(
    BlastContext {
      configs,
      materials,
      blasts,
      physics,
      targets,
      hits,
    }: BlastContext<'_>,
  ) -> XrfResult<()> {
    for Blast {
      section,
      position,
      owner,
    } in blasts.drain(..)
    {
      let Some(config) = configs.get(&section) else {
        log::warn!("Nothing named {section} explodes, so its blast at {position} is dropped");

        continue;
      };
      let source: Vec3 = position + Vec3::Y * Self::LIFT;
      let reached: usize = hits.len();

      for target in targets {
        let share: f32 = Self::find_share(physics, materials, config, source, target)?;

        if share < Self::LEAST_SHARE {
          continue;
        }

        let away: Vec3 = (target.get_center() - source).normalize_or(Vec3::Y);

        hits.push(Hit {
          target: target.object,
          owner,
          weapon: None,
          bone: None,
          kind: config.kind,
          power: config.power * share,
          armor_piercing: 0.0,
          direction: (away + Vec3::Y * config.up_throw).normalize_or(Vec3::Y),
          impulse: config.impulse * Self::IMPULSE_SCALE * share,
        });
      }

      log::debug!(
        "{section} exploded at {position}, reaching {} bodies",
        hits.len() - reached
      );
    }

    Ok(())
  }

  /// Returns the share of the blast at `source` that reaches `target`, a little over 1 at most: none out of its
  /// reach, else the mean of what reaches the points it is traced to (`CExplosive::ExplosionEffect`).
  fn find_share(
    physics: &PhysicsWorld,
    materials: &BulletMaterials,
    config: &BlastConfig,
    source: Vec3,
    target: &BlastTarget,
  ) -> XrfResult<f32> {
    if target.contains(source) {
      return Ok(1.0);
    }

    if target.get_center().distance(source) > config.radius + target.height / 2.0 {
      return Ok(0.0);
    }

    let points: [Vec3; 5] = target.find_points(source);
    let mut share: f32 = 0.0;

    for point in points {
      let ray: Vec3 = point - source;
      let falloff: f32 =
        config.radius.powi(2) / (ray.length_squared() * (Self::EDGE_FALLOFF - 1.0) + config.radius.powi(2));

      share += falloff
        * target.get_shown_share(ray.normalize_or(Vec3::X))
        * Self::find_passed_share(physics, materials, source, ray)?;
    }

    Ok(share / points.len() as f32)
  }

  /// Returns the share of a blast the level's faces let through along `ray` from `source`, each by its material's shoot
  /// factor (`CExplosive::TestPassEffect`).
  fn find_passed_share(physics: &PhysicsWorld, materials: &BulletMaterials, source: Vec3, ray: Vec3) -> XrfResult<f32> {
    Ok(
      physics
        .cast_level_ray(source, ray)?
        .iter()
        // A face is met from its front alone, so a wall of two counts once.
        .filter(|face| face.normal.dot(ray) < 0.0)
        .map(|face| (1.0 - materials.get(face.material).shoot_factor).max(0.0))
        .product(),
    )
  }
}
