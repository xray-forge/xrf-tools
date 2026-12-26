use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_math::Aabb;
use xrf_math::glam::Vec3;
use xrf_physics::LevelRayHit;

use crate::config::ballistics_config::BallisticsConfig;
use crate::flight::bullet::Bullet;
use crate::flight::bullet_trajectory::BulletTrajectory;
use crate::hit::bullet_contact::BulletContact;
use crate::hit::bullet_surface::BulletSurface;
use crate::system::ballistics::Ballistics;
use crate::system::flight_context::FlightContext;
use crate::target::body_ray_hit::BodyRayHit;

impl Ballistics<'_> {
  /// Speed in m/s below which a bullet is removed.
  const MIN_SPEED: f32 = 1.0;

  /// Most trajectory restarts in one step before a bullet is removed.
  const MAX_RESTARTS: u32 = 32;

  /// Metres a bullet flies before it can hit its shooter (`parent_ignore_distance`).
  const OWNER_IGNORE_DISTANCE: f32 = 3.0;

  /// Flies `bullet` for `delta` seconds, one straight line at a time, and returns whether it still flies
  /// (`process_bullet`).
  ///
  /// After a hit the trajectory starts again at the surface with the rest of the step.
  pub(crate) fn fly(&self, bullet: &mut Bullet, delta: f32, context: &mut FlightContext<'_>) -> XrfResult<bool> {
    let config: &BallisticsConfig = self.get_config();
    let mut low: f32 = bullet.life_time;
    let mut high: f32 = low + delta;
    let mut restarts: u32 = 0;

    loop {
      if bullet.speed < Self::MIN_SPEED || restarts >= Self::MAX_RESTARTS {
        return Ok(false);
      }

      let time: f32 = bullet.pick_time(config, low, high);

      if time == low {
        return Ok(false);
      }

      if let Some(collide_time) = self.trace(bullet, low, time, context)? {
        restarts += 1;
        low = 0.0;
        high -= collide_time;

        if BulletTrajectory::is_similar(low, high) || BulletTrajectory::is_zero(bullet.speed) {
          return Ok(!BulletTrajectory::is_zero(bullet.speed));
        }

        continue;
      }

      if !self.advance(bullet, time, context.physics.get_level_bounds()) {
        return Ok(false);
      }

      if BulletTrajectory::is_similar(time, high) {
        return Ok(true);
      }

      low = time;
    }
  }

  /// Traces the straight line between times `low` and `high` of `bullet`'s trajectory and applies its first hit
  /// (`trajectory_check_error`).
  ///
  /// Returns the time of the hit, or `None` when the line hits nothing. Contacts are taken nearest first, skipping any
  /// the bullet meets at time zero, such as the face it starts on. After a hit the trajectory starts again there with
  /// the bullet's new direction and speed.
  ///
  /// Another creature's bullet that reaches the living player draws once whether it hits, and on a miss ignores the
  /// player's body.
  fn trace(&self, bullet: &mut Bullet, low: f32, high: f32, context: &mut FlightContext<'_>) -> XrfResult<Option<f32>> {
    let config: &BallisticsConfig = self.get_config();
    let start: Vec3 = bullet.trajectory.get_position(config, low);
    let line: Vec3 = bullet.trajectory.get_position(config, high) - start;
    let length: f32 = line.length();

    if BulletTrajectory::is_zero(length) {
      return Ok(None);
    }

    bullet.has_ricocheted = false;
    bullet.direction = line / length;

    let crossed: Vec<BulletContact> = Self::find_contacts(bullet, start, line, context)?;
    let mut met: Option<(f32, Vec3)> = None;
    let mut nearest: Option<f32> = None;
    let mut is_player_missed: Option<bool> = None;

    for hit in &crossed {
      if Self::is_chance_target(bullet, hit, context.player)
        && *is_player_missed.get_or_insert_with(|| self.is_missed(bullet, hit.distance, context))
      {
        continue;
      }

      nearest.get_or_insert(hit.distance);

      // Each contact changes the bullet's direction, so later ones are placed along the new direction, as X-Ray does.
      let point: Vec3 = bullet.position + bullet.direction * hit.distance;
      let (time, position): (f32, Vec3) = self.collide(bullet, point, high);

      met = Some((time, position));

      if BulletTrajectory::is_zero(bullet.speed) {
        break;
      }

      if BulletTrajectory::is_zero(time) {
        continue;
      }

      self.strike(bullet, hit, position, context);

      break;
    }

    let Some((time, position)) = met.filter(|(time, _)| *time != 0.0) else {
      return Ok(None);
    };

    bullet.trajectory = BulletTrajectory {
      start_position: position,
      start_velocity: bullet.direction * bullet.speed,
    };
    bullet.position = position;
    bullet.life_time = 0.0;
    bullet.distance += nearest.unwrap_or(0.0);

    Ok(Some(time))
  }

  /// Returns the level faces and bone shapes a line from `start` along `line` crosses, nearest first and a face before
  /// a shape at the same distance (`CObjectSpace::RayQuery`).
  ///
  /// The shooter's body is left out until the bullet has flown [`Self::OWNER_IGNORE_DISTANCE`], as in `test_callback`.
  /// X-Ray also checks there whether the bullet ricocheted, but clears that flag before every query, so distance alone
  /// decides.
  fn find_contacts(
    bullet: &Bullet,
    start: Vec3,
    line: Vec3,
    context: &FlightContext<'_>,
  ) -> XrfResult<Vec<BulletContact>> {
    let skipped: Option<ObjectId> = (bullet.distance < Self::OWNER_IGNORE_DISTANCE).then_some(bullet.owner);
    let faces = context
      .physics
      .cast_level_ray(start, line)?
      .into_iter()
      .map(|hit: LevelRayHit| BulletContact {
        distance: hit.distance,
        material: hit.material,
        surface: BulletSurface::Face { normal: hit.normal },
      });
    let bodies = context
      .targets
      .cast_ray(start, line, skipped)
      .into_iter()
      .map(|hit: BodyRayHit| BulletContact {
        distance: hit.distance,
        material: hit.material,
        surface: BulletSurface::Body {
          target: hit.target,
          center: hit.center,
        },
      });
    let mut contacts: Vec<BulletContact> = faces.chain(bodies).collect();

    contacts.sort_by(|left, right| left.distance.total_cmp(&right.distance));

    Ok(contacts)
  }

  /// Returns whether `hit` is on the living `player`, whom `bullet` may miss unless the player fired it.
  fn is_chance_target(bullet: &Bullet, hit: &BulletContact, player: Option<ObjectId>) -> bool {
    let BulletSurface::Body { target, .. } = hit.surface else {
      return false;
    };

    Some(target.object) == player && target.object != bullet.owner
  }

  /// Draws whether `bullet` misses the player `distance` metres ahead (`test_callback`). A certain hit draws nothing.
  ///
  /// X-Ray draws when the line crosses the player's bounding sphere. Drawing at the first shape keeps the odds and
  /// leaves the draws of a bullet that passes by unchanged.
  fn is_missed(&self, bullet: &Bullet, distance: f32, context: &mut FlightContext<'_>) -> bool {
    let chance: f32 = bullet.get_hit_chance(self.get_config(), distance);

    chance < 1.0 && !context.random.chance(chance)
  }

  /// Sets the speed and direction of `bullet` where it meets `position` on the traced line, no later than `high`
  /// (`update_bullet`).
  ///
  /// Returns the time and place of the meeting. Before the bullet only falls, the place is the arc's own point at that
  /// time.
  fn collide(&self, bullet: &mut Bullet, position: Vec3, high: f32) -> (f32, Vec3) {
    let config: &BallisticsConfig = self.get_config();
    let resistance: f32 = config.air_resistance;
    let trajectory: BulletTrajectory = bullet.trajectory;
    let (time, position): (f32, Vec3) = if resistance * (bullet.life_time + BulletTrajectory::FALL_EPSILON) >= 1.0 {
      let fall_time: f32 = (1.0 / resistance - BulletTrajectory::FALL_EPSILON).max(0.0);

      (self.find_falling_time(bullet, position, high, fall_time), position)
    } else if trajectory.is_vertical() {
      (self.find_falling_time(bullet, position, high, 0.0), position)
    } else {
      let across: f32 = BulletTrajectory::get_across(position - trajectory.start_position).length();
      let speed: f32 = BulletTrajectory::get_across(trajectory.start_velocity).length();
      let time: f32 = if resistance > 0.0 {
        (1.0 - (1.0 - (2.0 * resistance * across / speed).clamp(0.0, 1.0)).sqrt()) / resistance
      } else {
        across / speed
      };
      let time: f32 = BulletTrajectory::clamp(time, bullet.life_time, high);

      (time, trajectory.get_position(config, time))
    };
    let velocity: Vec3 = trajectory.get_velocity(config, time);

    bullet.speed = velocity.length();
    bullet.direction = velocity.normalize_or_zero();

    (time, position)
  }

  /// Returns the time at which `bullet`, only falling from `fall_time` on, meets `position`, no later than `high`
  /// (`update_bullet_gravitation`).
  ///
  /// The time follows from the horizontal distance, or from gravity alone for a vertical fall.
  fn find_falling_time(&self, bullet: &Bullet, position: Vec3, high: f32, fall_time: f32) -> f32 {
    let config: &BallisticsConfig = self.get_config();
    let fall_position: Vec3 = bullet.trajectory.get_position(config, fall_time);
    let fall_velocity: Vec3 = bullet.trajectory.get_velocity(config, fall_time);
    let across: f32 = BulletTrajectory::get_across(fall_velocity).length();
    let time: f32 = if BulletTrajectory::is_zero(across) {
      let speed: f32 = fall_velocity.length();
      let distance: f32 = fall_position.distance(position);

      // Without gravity the fall is a straight line at the bullet's speed, the formula's limit.
      if config.gravity > 0.0 {
        fall_time + ((speed * speed + 2.0 * distance * config.gravity).sqrt() - speed) / config.gravity
      } else {
        fall_time + distance / speed
      }
    } else {
      fall_time + BulletTrajectory::get_across(position - fall_position).length() / across
    };

    BulletTrajectory::clamp(time, bullet.life_time, high)
  }

  /// Moves `bullet` to its trajectory's point at `time` and returns whether it still flies (`try_update_bullet`).
  ///
  /// The bullet is removed when that exceeds its range, or when it stood outside the level's box, which is open above.
  /// Its speed and direction become the trajectory's at the previous life time, as in X-Ray.
  fn advance(&self, bullet: &mut Bullet, time: f32, bounds: Option<Aabb>) -> bool {
    let config: &BallisticsConfig = self.get_config();
    let position: Vec3 = bullet.trajectory.get_position(config, time);

    bullet.distance += bullet.position.distance(position);

    if bullet.distance >= bullet.max_distance {
      return false;
    }

    if let Some(Aabb { min: low, max: high }) = bounds {
      let at: Vec3 = bullet.position;

      if at.x < low.x || at.x > high.x || at.y < low.y || at.z < low.z || at.z > high.z {
        return false;
      }
    }

    let velocity: Vec3 = bullet.trajectory.get_velocity(config, bullet.life_time);

    bullet.speed = velocity.length();

    if BulletTrajectory::is_zero(bullet.speed) {
      return false;
    }

    bullet.position = position;
    bullet.direction = velocity.normalize_or_zero();
    bullet.life_time = time;

    true
  }
}
