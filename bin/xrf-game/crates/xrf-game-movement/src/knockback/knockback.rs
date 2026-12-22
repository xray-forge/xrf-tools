use xrf_collections::BTreeMap;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::knockback::knockback_context::KnockbackContext;
use crate::mode::movement_mode::MovementMode;

/// Throws the living by the hits they take: a hit adds its impulse over the body's mass to how the body goes. One moved
/// by keys is stopped and thrown by the kinds that do so to X-Ray's actor (`CPHMovementControl::ApplyHit`). One that
/// walks by its own mind, which X-Ray never throws, is thrown by a blast, or by any hit hard enough. The rules keep no
/// state: a throw waits on its mover for the next step.
#[derive(Clone, Copy, Debug)]
pub struct Knockback;

impl Knockback {
  /// Most speed in m/s a hit throws at: X-Ray stops a thrown actor after 0.3 s, where a throw here flies on until it
  /// lands. Held to this, a boar's charge, 22 m/s by its config, throws about as far.
  pub const MOST_SPEED: f32 = 10.0;

  /// Least speed in m/s at which a hit takes a body off its feet at all.
  pub const LEAST_SPEED: f32 = 0.5;

  /// Least speed in m/s at which any hit but a blast's throws a creature: more than a rifle's bullet gives a man, less
  /// than a charge.
  pub const LEAST_STRIKE_SPEED: f32 = 3.0;

  /// Seconds X-Ray pushes an actor for, its feet held by no ground (`CPHMovementControl::ApplyImpulse`).
  const ACTOR_PUSH_TIME: f32 = 0.3;

  /// Least part of a creature's throw that goes up, as one along the ground would end where it began.
  const LEAST_LIFT: f32 = 0.3;

  /// Stops and throws the living targets of the context's hits, each by the hardest it took: several at once, as a
  /// shot's pellets, throw no harder than one.
  pub fn step(
    time: &LoopTime,
    KnockbackContext {
      hits,
      movers,
      bodies,
      objects,
      mass,
    }: KnockbackContext<'_>,
  ) {
    let mut throws: BTreeMap<ObjectId, Vec3> = BTreeMap::new();

    for hit in hits.iter().filter(|hit| objects.is_alive(hit.target)) {
      let Some(mut mover) = movers.get_mut(hit.target, time.tick) else {
        continue;
      };
      let push: Vec3 = Self::get_push(hit, mass(hit.target));
      let throw: Option<Vec3> = match bodies.get(hit.target) {
        Some(_) if mover.mode == MovementMode::Fly => None,
        Some(body) => {
          let is_on_ground: bool = body.walk.is_on_ground();

          if is_on_ground && Self::is_stopping(hit.kind) && mover.velocity != Vec3::ZERO {
            mover.velocity = Vec3::ZERO;
          }

          Self::find_actor_throw(hit.kind, push, is_on_ground)
        }
        None => Self::find_creature_throw(hit.kind, push),
      };

      if let Some(throw) = throw {
        let hardest: &mut Vec3 = throws.entry(hit.target).or_default();

        if throw.length_squared() > hardest.length_squared() {
          *hardest = throw;
        }
      }
    }

    for (id, throw) in throws {
      if let Some(mut mover) = movers.get_mut(id, time.tick) {
        mover.launch(throw);
      }
    }
  }

  /// Returns the change of velocity a hit of `kind` and `push` throws a body moved by keys by; `None` for one that
  /// throws none. One on the ground goes up enough to be in the air as long as X-Ray pushes it, so the ground's
  /// friction takes nothing of it.
  fn find_actor_throw(kind: HitKind, push: Vec3, is_on_ground: bool) -> Option<Vec3> {
    let lift: f32 = if is_on_ground {
      -PhysicsWorld::GRAVITY.y * Self::ACTOR_PUSH_TIME / 2.0
    } else {
      push.y
    };

    (matches!(kind, HitKind::Explosion | HitKind::Wound) && push.length() >= Self::LEAST_SPEED)
      .then(|| push.with_y(push.y.max(lift)))
  }

  /// Returns the change of velocity a hit of `kind` and `push` throws a creature by, up enough to leave the ground;
  /// `None` for one that does not move it.
  fn find_creature_throw(kind: HitKind, push: Vec3) -> Option<Vec3> {
    let speed: f32 = push.length();
    let least: f32 = match kind {
      HitKind::Explosion => Self::LEAST_SPEED,
      _ => Self::LEAST_STRIKE_SPEED,
    };

    (speed >= least).then(|| push.with_y(push.y.max(Self::LEAST_LIFT * speed)).normalize_or(Vec3::Y) * speed)
  }

  /// Returns the change of velocity `hit` gives a body of `mass`.
  fn get_push(hit: &Hit, mass: f32) -> Vec3 {
    hit.direction * (hit.impulse / mass).min(Self::MOST_SPEED)
  }

  /// Whether a hit of `kind` stops an actor on its feet.
  fn is_stopping(kind: HitKind) -> bool {
    matches!(kind, HitKind::Burn | HitKind::Shock | HitKind::Strike | HitKind::Wound)
  }
}
