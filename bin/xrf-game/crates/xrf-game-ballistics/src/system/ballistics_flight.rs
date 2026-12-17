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
  /// Speed in metres a second under which a bullet falls out of the flight.
  const MIN_SPEED: f32 = 1.0;

  /// Times a bullet's trajectory may start again in one step before it falls out of the flight.
  const MAX_RESTARTS: u32 = 32;

  /// Metres a bullet flies before it can strike its shooter (`parent_ignore_distance`).
  const OWNER_IGNORE_DISTANCE: f32 = 3.0;

  /// `process_bullet`: flies `bullet` `delta` seconds on from its life time, a picked straight line at a time; a line
  /// meeting a face starts the trajectory again where it met it, with what remains of the step. Answers whether the
  /// bullet flies on.
  pub(crate) fn fly(&self, bullet: &mut Bullet, (delta, context): (f32, &mut FlightContext<'_>)) -> XrfResult<bool> {
    let config: &BallisticsConfig = self.get_config();
    let mut low: f32 = bullet.life_time;
    let mut high: f32 = low + delta;
    let mut restarts: u32 = 0;

    loop {
      if bullet.speed < Self::MIN_SPEED || restarts >= Self::MAX_RESTARTS {
        return Ok(false);
      }

      let time: f32 = bullet.pick_time(config, (low, high));

      if time == low {
        return Ok(false);
      }

      if let Some(collide_time) = self.trace(bullet, (low, time), context)? {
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

  /// `trajectory_check_error`: traces the straight line from `low` to `high` on `bullet`'s trajectory through the level
  /// and its bodies, nearest contact first, each by `firetrace_callback`: one the bullet meets no time on is skipped,
  /// as is the face it starts on; the first it meets later is its hit, after which its trajectory starts again where it
  /// met it, heading as the hit left it. Another's bullet that reaches the living player draws once whether it hits it,
  /// and flies on as if no body stood there where it does not. Answers the seconds from `low`'s start to the meeting,
  /// `None` when the line meets nothing.
  fn trace(
    &self,
    bullet: &mut Bullet,
    (low, high): (f32, f32),
    context: &mut FlightContext<'_>,
  ) -> XrfResult<Option<f32>> {
    let config: &BallisticsConfig = self.get_config();
    let start: Vec3 = bullet.trajectory.get_position(config, low);
    let line: Vec3 = bullet.trajectory.get_position(config, high) - start;
    let length: f32 = line.length();

    if BulletTrajectory::is_zero(length) {
      return Ok(None);
    }

    bullet.has_ricocheted = false;
    bullet.direction = line / length;

    let crossed: Vec<BulletContact> = Self::find_contacts(bullet, (start, line), context)?;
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

      // The bullet's heading changes with each meeting, so later contacts are placed along the heading the last left,
      // as X-Ray places them.
      let point: Vec3 = bullet.position + bullet.direction * hit.distance;
      let (time, position): (f32, Vec3) = self.collide(bullet, (point, high));

      met = Some((time, position));

      if BulletTrajectory::is_zero(bullet.speed) {
        break;
      }

      if BulletTrajectory::is_zero(time) {
        continue;
      }

      self.strike(bullet, (hit, position), context);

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

  /// `CObjectSpace::RayQuery` for a bullet's line from `start` along `line`: the level's faces and the bodies' bone
  /// shapes it crosses, nearest first, a face before a shape as far. The shooter's body is left out while the bullet
  /// has flown less than [`Self::OWNER_IGNORE_DISTANCE`], as `test_callback` skips it; X-Ray also asks there whether
  /// the bullet ricocheted, but clears that before every query, so the distance alone decides.
  fn find_contacts(
    bullet: &Bullet,
    (start, line): (Vec3, Vec3),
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
      .cast_ray((start, line), skipped)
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

  /// Whether `hit` is on a body `bullet` may miss by chance: the living `player`'s, unless it fired the bullet.
  fn is_chance_target(bullet: &Bullet, hit: &BulletContact, player: Option<ObjectId>) -> bool {
    let BulletSurface::Body { target, .. } = hit.surface else {
      return false;
    };

    Some(target.object) == player && target.object != bullet.owner
  }

  /// `test_callback`'s draw of whether `bullet` misses the player it meets `distance` metres on. X-Ray draws as the
  /// line crosses the player's bounding sphere; drawn at its first shape instead, as likely, the draws of a bullet that
  /// passes it by stay as they were. A certain hit draws nothing.
  fn is_missed(&self, bullet: &Bullet, distance: f32, context: &mut FlightContext<'_>) -> bool {
    let chance: f32 = bullet.get_hit_chance(self.get_config(), distance);

    chance < 1.0 && !context.random.chance(chance)
  }

  /// `update_bullet`: when `bullet` meets the point `position` on the traced line, no later than `high`, setting its
  /// speed and heading to its trajectory's then; answers that time and where the meeting stands, which on the arc's
  /// first part is the arc's own point at that time.
  fn collide(&self, bullet: &mut Bullet, (position, high): (Vec3, f32)) -> (f32, Vec3) {
    let config: &BallisticsConfig = self.get_config();
    let resistance: f32 = config.air_resistance;
    let trajectory: BulletTrajectory = bullet.trajectory;
    let (time, position): (f32, Vec3) = if resistance * (bullet.life_time + BulletTrajectory::FALL_EPSILON) >= 1.0 {
      let fall_time: f32 = (1.0 / resistance - BulletTrajectory::FALL_EPSILON).max(0.0);

      (self.find_falling_time(bullet, (position, high), fall_time), position)
    } else if trajectory.is_vertical() {
      (self.find_falling_time(bullet, (position, high), 0.0), position)
    } else {
      let across: f32 = BulletTrajectory::get_across(position - trajectory.start_position).length();
      let speed: f32 = BulletTrajectory::get_across(trajectory.start_velocity).length();
      let time: f32 = if resistance > 0.0 {
        (1.0 - (1.0 - (2.0 * resistance * across / speed).clamp(0.0, 1.0)).sqrt()) / resistance
      } else {
        across / speed
      };
      let time: f32 = BulletTrajectory::clamp(time, (bullet.life_time, high));

      (time, trajectory.get_position(config, time))
    };
    let velocity: Vec3 = trajectory.get_velocity(config, time);

    bullet.speed = velocity.length();
    bullet.direction = velocity.normalize_or_zero();

    (time, position)
  }

  /// `update_bullet_gravitation`: when `bullet`, only falling from `fall_time` on, meets `position`, no later than
  /// `high`: by the way it goes across the ground, or straight down by gravity when it goes none.
  fn find_falling_time(&self, bullet: &Bullet, (position, high): (Vec3, f32), fall_time: f32) -> f32 {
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

    BulletTrajectory::clamp(time, (bullet.life_time, high))
  }

  /// `try_update_bullet`: moves `bullet` to its trajectory's point at `time`, counting the way it flew, unless that
  /// takes it past its range or it stood out of the level's box, open above. Its speed and heading become its
  /// trajectory's at the life time it left, as X-Ray takes them. Answers whether it flies on.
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
