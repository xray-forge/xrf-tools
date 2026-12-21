use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;
use crate::config::bullet_material::BulletMaterial;
use crate::flight::bullet::Bullet;
use crate::flight::bullet_density::BulletDensity;
use crate::flight::bullet_trajectory::BulletTrajectory;
use crate::hit::bullet_contact::BulletContact;
use crate::hit::bullet_hit::BulletHit;
use crate::hit::bullet_hit_outcome::BulletHitOutcome;
use crate::hit::bullet_surface::BulletSurface;
use crate::system::ballistics::Ballistics;
use crate::system::flight_context::FlightContext;
use crate::target::bullet_target::BulletTarget;

impl Ballistics<'_> {
  /// Radians a ricochet's reflected way may turn (`ObjectHit`'s ten degrees).
  const RICOCHET_SPREAD: f32 = 10.0 * std::f32::consts::PI / 180.0;

  /// Radians a piercing bullet's way may bend (`ObjectHit`'s two degrees).
  const PIERCE_SPREAD: f32 = 2.0 * std::f32::consts::PI / 180.0;

  /// Lowest and highest chance draw a ricochet's turn must beat (`Random.randF(0.2f, 0.6f)`).
  const RICOCHET_DRAW: (f32, f32) = (0.2, 0.6);

  /// X-Ray's `EPS`, under which piercing counts as none.
  const PIERCE_EPSILON: f32 = 1e-5;

  /// `RegisterEvent` with `ObjectHit`: `bullet`, heading as it meets `hit` at `position`, first, at a level face, loses
  /// speed to the material it was inside and goes inside this one if it meets the face's front; a body's bone shape
  /// leaves that alone, its normal running from the shape's centre to the point. Then it passes a material its
  /// piercing needs none against, ricochets by a draw against how near the reflected way stays to its own unless the
  /// material or the round forbids it, sticks when its piercing falls short of the material's, or pierces, slowed by
  /// the share of its piercing it keeps. The hit, told as it met the surface, strikes with its power by the speed it
  /// kept and the impulse of the speed it lost.
  pub(crate) fn strike(
    &self,
    bullet: &mut Bullet,
    hit: &BulletContact,
    position: Vec3,
    context: &mut FlightContext<'_>,
  ) {
    let material: BulletMaterial = self.get_materials().get(hit.material);
    let direction: Vec3 = bullet.direction;
    let (normal, target): (Vec3, Option<BulletTarget>) = match hit.surface {
      BulletSurface::Face { normal } => {
        Self::enter_face(bullet, hit.distance, normal, material);

        (normal, None)
      }
      BulletSurface::Body { target, center } => {
        let outward: Vec3 = position - center;
        let normal: Vec3 = if BulletTrajectory::is_zero(outward.length_squared()) {
          -direction
        } else {
          outward.normalize()
        };

        (normal, Some(target))
      }
    };

    let speed: f32 = bullet.speed;
    let speed_factor: f32 = speed / bullet.max_speed;
    let piercing: f32 = bullet.armor_piercing;
    let pierced: f32 = if piercing > Self::PIERCE_EPSILON && piercing >= material.shoot_factor {
      (piercing - material.shoot_factor) / piercing
    } else {
      0.0
    };
    let outcome: BulletHitOutcome = if BulletTrajectory::is_similar(material.shoot_factor, 0.0) {
      BulletHitOutcome::Passed
    } else {
      self.deflect(bullet, normal, material, pierced, context)
    };
    let lost: f32 = if outcome == BulletHitOutcome::Passed || speed <= 0.0 {
      0.0
    } else {
      1.0 - bullet.speed / speed
    };

    context.hits.push(BulletHit {
      weapon: bullet.weapon,
      owner: bullet.owner,
      ammo: bullet.ammo.clone(),
      target,
      point: position,
      direction,
      normal,
      material: hit.material,
      power: bullet.power * speed_factor,
      impulse: bullet.impulse * speed_factor * lost,
      armor_piercing: piercing,
      outcome,
    });
  }

  /// `ObjectHit`'s density for a level face `distance` along the bullet's heading with front `normal`: the bullet loses
  /// speed to the material it was inside since it entered it, then is inside `material` if it meets the face's front,
  /// else outside any.
  fn enter_face(bullet: &mut Bullet, distance: f32, normal: Vec3, material: BulletMaterial) {
    let entered: Vec3 = bullet.position + bullet.direction * distance;

    if let Some(density) = bullet.density {
      bullet.speed = (bullet.speed - density.begin.distance(entered) * density.factor).max(0.0);
    }

    bullet.density = (normal.dot(bullet.direction) < 0.0).then_some(BulletDensity {
      begin: entered,
      factor: material.density_factor,
    });
  }

  /// The ricochet, stick or pierce of `ObjectHit` for a bullet meeting a surface of `normal` and `material`, which its
  /// piercing goes through by the share `pierced`: scales its speed and turns it as the outcome does.
  fn deflect(
    &self,
    bullet: &mut Bullet,
    normal: Vec3,
    material: BulletMaterial,
    pierced: f32,
    context: &mut FlightContext<'_>,
  ) -> BulletHitOutcome {
    let config: &BallisticsConfig = self.get_config();
    let direction: Vec3 = bullet.direction;
    let reflected: Vec3 = direction - normal * (2.0 * normal.dot(direction));
    let turned: Vec3 = Self::disperse(reflected, Self::RICOCHET_SPREAD, &mut context.random);
    let (low, high): (f32, f32) = Self::RICOCHET_DRAW;
    let draw: f32 = low + context.random.next_f32() * (high - low);
    let (scale, outcome): (f32, BulletHitOutcome) =
      if draw < direction.dot(turned) && !material.is_ricochet_blocked && bullet.is_ricochet_allowed {
        bullet.is_ricochet_allowed = false;
        bullet.direction = turned;
        bullet.has_ricocheted = true;

        (
          BulletTrajectory::clamp(
            1.0 - direction.dot(normal).abs() * config.collision_energy_min,
            0.0,
            config.collision_energy_max,
          ),
          BulletHitOutcome::Ricocheted,
        )
      } else if pierced < Self::PIERCE_EPSILON {
        (0.0, BulletHitOutcome::Stuck)
      } else {
        bullet.direction = Self::scatter(direction, Self::PIERCE_SPREAD, &mut context.random);

        (pierced, BulletHitOutcome::Pierced)
      };

    bullet.speed *= scale;

    outcome
  }
}
