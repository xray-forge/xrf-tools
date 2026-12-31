use std::f32::consts::{PI, TAU};
use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectPlace;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsWorld, SolidSweepHit};

use crate::projectile::projectile::Projectile;
use crate::projectile::projectile_contact::ProjectileContact;
use crate::projectile::projectile_definition::ProjectileDefinition;
use crate::projectile::projectile_motion::ProjectileMotion;
use crate::projectile::projectile_outcome::ProjectileOutcome;
use crate::target::body_sweep_hit::BodySweepHit;
use crate::target::bullet_targets::BulletTargets;

/// One projectile on its way through a tick.
///
/// It is a ball that keeps no state in the physics world, so its row and its object's place are all a save needs.
pub(crate) struct ProjectileFlight<'a> {
  pub(crate) definition: &'a ProjectileDefinition,
  pub(crate) physics: &'a PhysicsWorld,
  pub(crate) targets: &'a dyn BulletTargets,
  pub(crate) projectile: Projectile,
  pub(crate) motion: ProjectileMotion,
}

impl ProjectileFlight<'_> {
  /// Contacts taken in one tick at most, after which it waits for the next, so a crack cannot hold up the game.
  const MOST_CONTACTS: usize = 4;

  /// Gap in metres left to a surface it hit, so that it never starts a tick inside it.
  const SKIN: f32 = 0.005;

  /// Speed into a surface in metres a second under which it does not bounce. Gravity alone gives a lying body about
  /// a third of it in a tick.
  const LEAST_BOUNCE: f32 = 1.0;

  /// Speed in metres a second under which it comes to rest on ground that holds it.
  const REST_SPEED: f32 = 0.2;

  /// Metres within which it stays for [`Self::SETTLE_TIME`] to come to rest, as in a crease whose faces are each too
  /// steep to hold it.
  const SETTLE_DISTANCE: f32 = 0.02;

  const SETTLE_TIME: Duration = Duration::from_millis(250);

  /// Metres below it in which a body at rest has something to lie on, several times [`Self::SKIN`] as it may lean on
  /// steep faces.
  const SUPPORT_REACH: f32 = 0.02;

  /// Flies it through the tick of `time`, bouncing it off what it hits.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world cannot sweep its ball.
  pub(crate) fn fly(&mut self, time: &LoopTime) -> XrfResult<ProjectileOutcome> {
    self.projectile.is_resting = false;

    let acceleration: Vec3 = self.find_acceleration(time);
    let mut left: f32 = time.step.as_secs_f32();

    for _ in 0..Self::MOST_CONTACTS {
      let way: Vec3 = self.projectile.velocity * left + acceleration * (0.5 * left * left);

      if !PhysicsWorld::is_in_frame(self.motion.position + way) {
        return Ok(ProjectileOutcome::Lost);
      }

      let Some(contact) = self.find_contact(way)? else {
        self.motion.position += way;
        self.projectile.velocity += acceleration * left;

        break;
      };
      let flown: f32 = left * contact.fraction;

      self.motion.position += way * contact.fraction + contact.normal * Self::SKIN;
      self.projectile.velocity += acceleration * flown;
      self.projectile.has_bounced = true;
      left -= flown;

      if self.definition.fuse.on_contact {
        return Ok(ProjectileOutcome::Ended);
      }

      self.bounce(contact.normal);

      if contact.is_ground && self.is_held(contact.normal, time) && self.is_supported()? {
        self.rest();

        return Ok(ProjectileOutcome::Flying);
      }
    }

    if !self.is_in_level() {
      return Ok(ProjectileOutcome::Lost);
    }

    if self.has_settled(time) && self.is_supported()? {
      self.rest();
    } else {
      self.turn(time.step.as_secs_f32());
    }

    Ok(ProjectileOutcome::Flying)
  }

  /// Returns whether the level or a prop is right below it.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world cannot sweep its ball.
  pub(crate) fn is_supported(&self) -> XrfResult<bool> {
    let below: Option<SolidSweepHit> = self.physics.sweep_solid_sphere(
      self.motion.position,
      self.definition.radius,
      Vec3::NEG_Y * Self::SUPPORT_REACH,
    )?;

    Ok(below.is_some())
  }

  /// Lays it still where it is.
  fn rest(&mut self) {
    self.projectile.velocity = Vec3::ZERO;
    self.projectile.is_resting = true;
  }

  /// Returns whether it has stayed about one place long enough at the tick of `time`, after it hit something and with
  /// nothing driving it. Moves its anchor along when it has left the last one.
  fn has_settled(&mut self, time: &LoopTime) -> bool {
    let anchor: Vec3 = self.projectile.anchor;

    if self.motion.position.distance_squared(anchor) > Self::SETTLE_DISTANCE * Self::SETTLE_DISTANCE {
      self.projectile.anchor = self.motion.position;
      self.projectile.anchored = time.tick;

      return false;
    }

    self.projectile.has_bounced
      && !self.is_burning(time)
      && time.tick.saturating_sub(self.projectile.anchored) >= time.count_ticks(Self::SETTLE_TIME)
  }

  /// Returns its acceleration in the tick of `time`: gravity, and its engine while that burns. The engine pushes along
  /// the flight, or where it points while it stands still.
  fn find_acceleration(&self, time: &LoopTime) -> Vec3 {
    let gravity: Vec3 = PhysicsWorld::GRAVITY * self.definition.gravity_scale;

    match &self.definition.engine {
      Some(engine) if self.is_burning(time) => {
        let forward: Vec3 = self
          .projectile
          .velocity
          .try_normalize()
          .unwrap_or_else(|| ObjectPlace::get_forward(self.motion.direction));

        gravity + forward * engine.acceleration + Vec3::Y * engine.lift
      }
      _ => gravity,
    }
  }

  /// Returns whether its engine burns in the tick of `time`.
  fn is_burning(&self, time: &LoopTime) -> bool {
    self
      .projectile
      .find_burn_left(self.definition, time)
      .is_some_and(|left| !left.is_zero())
  }

  /// Returns the first contact on its `way`: a solid face, a prop or a creature's body.
  fn find_contact(&self, way: Vec3) -> XrfResult<Option<ProjectileContact>> {
    if way.length_squared() <= f32::MIN_POSITIVE {
      return Ok(None);
    }

    let ground: Option<SolidSweepHit> =
      self
        .physics
        .sweep_solid_sphere(self.motion.position, self.definition.radius, way)?;
    let ground: Option<ProjectileContact> = ground.map(|hit| ProjectileContact {
      fraction: hit.fraction,
      normal: hit.normal,
      is_ground: true,
    });
    let body: Option<ProjectileContact> = self.find_body_contact(way);

    Ok(
      ground
        .into_iter()
        .chain(body)
        .min_by(|contact, other| contact.fraction.total_cmp(&other.fraction)),
    )
  }

  /// Returns the first contact on its `way` with a creature's body, other than its owner's before it hit anything.
  fn find_body_contact(&self, way: Vec3) -> Option<ProjectileContact> {
    let BodySweepHit { distance, normal } = self.targets.sweep_sphere(
      self.motion.position,
      self.definition.radius,
      way,
      (!self.projectile.has_bounced).then_some(self.projectile.owner),
    )?;

    Some(ProjectileContact {
      fraction: distance / way.length(),
      normal,
      is_ground: false,
    })
  }

  /// Turns its velocity off a surface of `normal`: back by its bounciness, and slowed along the surface by a friction
  /// in proportion to the push, as Coulomb's law has it.
  fn bounce(&mut self, normal: Vec3) {
    let into: f32 = -self.projectile.velocity.dot(normal);
    let along: Vec3 = self.projectile.velocity + normal * into;
    let back: f32 = if into < Self::LEAST_BOUNCE {
      0.0
    } else {
      into * self.definition.bounciness
    };
    let speed: f32 = along.length();
    let slowed: f32 = (speed - self.definition.friction * (into + back)).max(0.0);

    self.projectile.velocity = along.normalize_or_zero() * slowed + normal * back;
  }

  /// Returns whether ground of `normal` holds it still: it is slow, nothing drives it, and its friction outweighs the
  /// slope.
  fn is_held(&self, normal: Vec3, time: &LoopTime) -> bool {
    self.projectile.velocity.length() < Self::REST_SPEED
      && normal.y > 0.0
      && normal.with_y(0.0).length() <= self.definition.friction * normal.y
      && !self.is_burning(time)
  }

  /// Returns whether it is still over the level, whose bounds are open above, and within the physics world.
  fn is_in_level(&self) -> bool {
    let position: Vec3 = self.motion.position;

    PhysicsWorld::is_in_frame(position)
      && self.physics.get_level_bounds().is_none_or(|bounds| {
        (bounds.min.x..=bounds.max.x).contains(&position.x)
          && (bounds.min.z..=bounds.max.z).contains(&position.z)
          && position.y >= bounds.min.y
      })
  }

  /// Turns it by `seconds` of its spin.
  fn turn(&mut self, seconds: f32) {
    let spin: f32 = self.definition.spin.to_radians();
    let direction: Vec3 = self.motion.direction;

    if self.definition.is_facing_flight {
      let facing: Vec3 = match self.projectile.velocity {
        Vec3::ZERO => direction,
        velocity => ObjectPlace::get_pitched_facing(velocity),
      };

      self.motion.direction = facing.with_z(Self::wrap(direction.z + spin * seconds));

      return;
    }

    // What has hit something rolls no faster than it moves.
    let rolled: f32 = if self.projectile.has_bounced {
      spin.min(self.projectile.velocity.length() / self.definition.radius)
    } else {
      spin
    };

    self.motion.direction.x = Self::wrap(direction.x - rolled * seconds);
  }

  /// Returns `angle` within half a turn of zero.
  fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
  }
}
