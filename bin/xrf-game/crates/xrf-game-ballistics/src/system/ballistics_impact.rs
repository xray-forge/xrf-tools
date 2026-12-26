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
  /// Most radians a ricochet's reflected direction may turn (ten degrees in `ObjectHit`).
  const RICOCHET_SPREAD: f32 = 10.0 * std::f32::consts::PI / 180.0;

  /// Most radians a piercing bullet may bend (two degrees in `ObjectHit`).
  const PIERCE_SPREAD: f32 = 2.0 * std::f32::consts::PI / 180.0;

  /// Range of the draw that the cosine of a ricochet's turn must exceed (`Random.randF(0.2f, 0.6f)`).
  const RICOCHET_DRAW: (f32, f32) = (0.2, 0.6);

  /// Piercing below this counts as none (`EPS`).
  const PIERCE_EPSILON: f32 = 1e-5;

  /// Applies `hit` at `position` to `bullet` and records it (`RegisterEvent` with `ObjectHit`).
  ///
  /// A level face first takes the speed lost in the material the bullet was inside, and the bullet enters the new one
  /// through a front face. Bodies leave that unchanged, and their normal points from the shape's centre to the point.
  ///
  /// A material without a shoot factor lets the bullet pass; any other makes it ricochet, stick or pierce as `deflect`
  /// decides. The recorded hit has the direction before the outcome, power scaled by the speed left and impulse scaled
  /// by the speed lost.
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

  /// Takes from `bullet` the speed lost in the material it was inside, then puts it inside `material` when it meets the
  /// front of the face, else in none (`ObjectHit`).
  ///
  /// The face lies `distance` along the bullet's direction and has the front `normal`.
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

  /// Decides whether a bullet ricochets, sticks or pierces (`ObjectHit`), and changes its speed and direction to match.
  ///
  /// `pierced` is the share of its piercing the bullet keeps through `material`. It ricochets when a draw is below the
  /// cosine between its direction and the randomly turned reflection, unless the material or the round forbids it.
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
