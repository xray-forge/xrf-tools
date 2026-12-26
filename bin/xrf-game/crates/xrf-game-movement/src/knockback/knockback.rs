use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsWorld, RagdollShape};

use crate::knockback::body_build::BodyBuild;
use crate::knockback::knockback_context::KnockbackContext;
use crate::knockdown::blow::Blow;
use crate::knockdown::knockdown_context::KnockdownContext;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::state::knockdown::Knockdown;
use crate::mode::movement_mode::MovementMode;

/// Moves bodies by the hits they take, each adding its impulse over the body's mass to the velocity.
///
/// A body moved by keys is stopped and shoved by the hit kinds that do so to X-Ray's actor
/// (`CPHMovementControl::ApplyHit`). Any other creature, which X-Ray never moves, is shoved by a blast or a hit hard
/// enough. The hardest hits knock their target down, and the dead fall as what killed them struck.
///
/// The rules keep no state: a shove waits on its mover for the next step, and a fall in its [`Knockdown`] row.
#[derive(Clone, Copy, Debug)]
pub struct Knockback;

impl Knockback {
  /// Most speed in m/s a hit gives.
  ///
  /// X-Ray stops a thrown actor after 0.3 s, but a throw here flies on until it lands. With this limit a boar's charge,
  /// 22 m/s by its config, throws about as far.
  pub const MOST_SPEED: f32 = 10.0;

  /// Least speed in m/s at which a hit shoves a body.
  pub const LEAST_SPEED: f32 = 0.5;

  /// Least speed in m/s at which a hit other than a blast moves a creature or knocks anyone down: more than a rifle
  /// bullet gives a man, less than a charge.
  pub const LEAST_STRIKE_SPEED: f32 = 3.0;

  /// Seconds X-Ray pushes an actor for, with no ground holding its feet (`CPHMovementControl::ApplyImpulse`).
  const ACTOR_PUSH_TIME: f32 = 0.3;

  /// Least upward share of a throw, as one along the ground would end where it began.
  const LEAST_LIFT: f32 = 0.3;

  /// Most speed in m/s a hit adds to a falling body it does not knock down again.
  const MOST_FALLING_SPEED: f32 = 1.0;

  /// Applies the context's hits to their targets, then knocks down the creatures in `asked` and every dead one that has
  /// not fallen.
  ///
  /// Only the hardest hit on a target throws it, so a shot's several pellets throw no harder than one.
  ///
  /// # Errors
  ///
  /// Returns an error when a creature struck has no record, or the physics world refuses to remove its character.
  pub fn step(mut context: KnockbackContext<'_>) -> XrfResult {
    let mut hardest: BTreeMap<ObjectId, &Hit> = BTreeMap::new();

    for hit in context.hits {
      if !Knockdowns::is_dead(context.knockdown.objects, hit.target) {
        Self::stop(&mut context.knockdown, hit);
      }

      let hardest: &mut &Hit = hardest.entry(hit.target).or_insert(hit);

      if hit.impulse > hardest.impulse {
        *hardest = hit;
      }
    }

    for (id, hit) in &hardest {
      if !Knockdowns::is_dead(context.knockdown.objects, *id) {
        Self::strike(&mut context, *id, hit)?;
      } else if hit.kind == HitKind::Explosion && context.knockdown.knockdowns.contains(*id) {
        Self::throw_again(&mut context, *id, hit)?;
      }
    }

    for (id, change) in context.asked {
      Knockdowns::begin(
        &mut context.knockdown,
        *id,
        Blow {
          change: *change,
          struck: None,
        },
      )?;
    }

    Self::drop_dead(&mut context, &hardest)
  }

  /// Stops the target of `hit` when it walks on the ground by keys and the hit's kind stops an actor.
  fn stop(knockdown: &mut KnockdownContext<'_>, hit: &Hit) {
    let is_stopped: bool = Self::is_stopping(hit.kind)
      && knockdown
        .bodies
        .get(hit.target)
        .is_some_and(|body| body.walk.is_on_ground());

    if is_stopped
      && let Some(mut mover) = knockdown.movers.get_mut(hit.target, knockdown.time.tick)
      && mover.mode == MovementMode::Walk
      && mover.velocity != Vec3::ZERO
    {
      mover.velocity = Vec3::ZERO;
    }
  }

  /// Knocks living creature `id` down by `hit`, or shoves it when the hit is too weak, the creature still steady, or a
  /// fall impossible.
  fn strike(context: &mut KnockbackContext<'_>, id: ObjectId, hit: &Hit) -> XrfResult {
    let Some(mover) = context.knockdown.movers.get(id) else {
      return Ok(());
    };
    let (mode, is_steady): (MovementMode, bool) = (mover.mode, context.knockdown.time.tick < mover.steady_until);

    if mode == MovementMode::Down {
      return Self::throw_again(context, id, hit);
    }

    let build: BodyBuild = Self::get_build(context, id);
    let push: Vec3 = Self::get_push(hit, build.mass);
    let is_actor: bool = context.knockdown.bodies.contains(id);
    let is_felling: bool = !is_steady && Self::is_felling(hit.kind, push.length(), &build, is_actor);

    if is_felling {
      let blow: Blow = Blow {
        change: Self::lift(push),
        struck: Self::find_struck(context, id, hit),
      };

      if Knockdowns::begin(&mut context.knockdown, id, blow)? {
        return Ok(());
      }
    }

    let shove: Option<Vec3> = match context.knockdown.bodies.get(id) {
      Some(_) if mode == MovementMode::Fly => None,
      Some(body) => Self::find_actor_shove(hit.kind, push, body.walk.is_on_ground()),
      None => Self::find_creature_shove(hit.kind, push),
    };
    let shove: Option<Vec3> = shove.map(|shove| {
      if is_steady {
        shove.clamp_length_max(Self::LEAST_STRIKE_SPEED)
      } else {
        shove
      }
    });

    if let Some(shove) = shove
      && let Some(mut mover) = context.knockdown.movers.get_mut(id, context.knockdown.time.tick)
    {
      mover.launch(shove);
    }

    Ok(())
  }

  /// Applies `hit` to creature `id`, which is down.
  ///
  /// A blast hard enough throws the living once more and the dead each time. Any other hit only pushes a body that
  /// still falls.
  fn throw_again(context: &mut KnockbackContext<'_>, id: ObjectId, hit: &Hit) -> XrfResult {
    let Some(down) = context.knockdown.knockdowns.get(id) else {
      return Ok(());
    };
    let (is_falling, is_rethrown): (bool, bool) = (down.is_falling(), down.is_rethrown);
    let is_dead: bool = Knockdowns::is_dead(context.knockdown.objects, id);
    let build: BodyBuild = Self::get_build(context, id);
    let push: Vec3 = Self::get_push(hit, build.mass);
    let struck: Option<usize> = Self::find_struck(context, id, hit);

    if hit.kind == HitKind::Explosion && push.length() >= build.knockdown_speed && (is_dead || !is_rethrown) {
      Knockdowns::begin(
        &mut context.knockdown,
        id,
        Blow {
          change: Self::lift(push),
          struck,
        },
      )?;
    } else if is_falling {
      Knockdowns::push(
        &mut context.knockdown,
        id,
        Blow {
          change: push.clamp_length_max(Self::MOST_FALLING_SPEED),
          struck,
        },
      );
    }

    Ok(())
  }

  /// Knocks down the dead that have not fallen yet, each by the hardest of `hits` it took this tick.
  ///
  /// The dead past the part budget play their death motion and fall once there is room.
  fn drop_dead(context: &mut KnockbackContext<'_>, hits: &BTreeMap<ObjectId, &Hit>) -> XrfResult {
    let KnockdownContext {
      objects,
      movers,
      knockdowns,
      ..
    } = &context.knockdown;
    let dead: Vec<ObjectId> = movers
      .iter()
      .map(|(id, _)| id)
      .filter(|id| Knockdowns::is_dead(objects, *id))
      .filter(|id| knockdowns.get(*id).is_none_or(Knockdown::is_rising))
      .collect();

    if dead.is_empty() {
      return Ok(());
    }

    // Counted once for all, as many dead may wait for several ticks.
    let mut left: usize = Knockdowns::PART_BUDGET.saturating_sub(Knockdowns::count_falling(knockdowns, objects));

    for id in dead {
      let Some(parts) = context
        .knockdown
        .ragdolls
        .find_ragdoll(id)
        .map(RagdollShape::count_parts)
      else {
        continue;
      };

      if parts > left {
        continue;
      }

      let hit: Option<&Hit> = hits.get(&id).copied();
      let change: Vec3 = hit.map_or(Vec3::ZERO, |hit| {
        let build: BodyBuild = Self::get_build(context, id);
        let factor: f32 = match hit.kind {
          HitKind::Explosion => 1.0,
          _ => build.fatal_factor,
        };

        Self::get_push(hit, build.mass / factor)
      });
      let struck: Option<usize> = hit.and_then(|hit| Self::find_struck(context, id, hit));

      if Knockdowns::begin(&mut context.knockdown, id, Blow { change, struck })? {
        left -= parts;
      }
    }

    Ok(())
  }

  /// Returns whether a hit of `kind` that gives a body of `build` the speed `speed` knocks it down.
  ///
  /// A blast uses the body's own threshold and any other hit [`Self::LEAST_STRIKE_SPEED`]. Of those other hits, only a
  /// wound knocks down an actor moved by keys.
  fn is_felling(kind: HitKind, speed: f32, build: &BodyBuild, is_actor: bool) -> bool {
    match kind {
      HitKind::Explosion => speed >= build.knockdown_speed,
      HitKind::Wound => speed >= Self::LEAST_STRIKE_SPEED,
      _ => !is_actor && speed >= Self::LEAST_STRIKE_SPEED,
    }
  }

  /// Returns the build of creature `id`, looked up by an empty section when it has no record.
  fn get_build(context: &KnockbackContext<'_>, id: ObjectId) -> BodyBuild {
    let section: &str = context
      .knockdown
      .objects
      .get_records()
      .get(id)
      .map_or("", |record| record.section.as_str());

    (context.get_build)(section)
  }

  /// Returns the ragdoll part of creature `id` that `hit` struck, or `None` for a hit on no bone.
  fn find_struck(context: &KnockbackContext<'_>, id: ObjectId, hit: &Hit) -> Option<usize> {
    (context.find_part)(id, hit.bone.as_deref()?)
  }

  /// Returns the velocity change of a hit of `kind` and `push` on a body moved by keys, or `None` when it does not
  /// shove it.
  ///
  /// A body on the ground is lifted enough to stay in the air as long as X-Ray pushes it, so ground friction takes none
  /// of the speed.
  fn find_actor_shove(kind: HitKind, push: Vec3, is_on_ground: bool) -> Option<Vec3> {
    let lift: f32 = if is_on_ground {
      -PhysicsWorld::GRAVITY.y * Self::ACTOR_PUSH_TIME / 2.0
    } else {
      push.y
    };

    (matches!(kind, HitKind::Explosion | HitKind::Wound) && push.length() >= Self::LEAST_SPEED)
      .then(|| push.with_y(push.y.max(lift)))
  }

  /// Returns the velocity change of a hit of `kind` and `push` on a creature, lifted off the ground, or `None` when it
  /// does not move it.
  fn find_creature_shove(kind: HitKind, push: Vec3) -> Option<Vec3> {
    let least: f32 = match kind {
      HitKind::Explosion => Self::LEAST_SPEED,
      _ => Self::LEAST_STRIKE_SPEED,
    };

    (push.length() >= least).then(|| Self::lift(push))
  }

  /// Returns `push` turned up enough to leave the ground, at the same speed.
  fn lift(push: Vec3) -> Vec3 {
    let speed: f32 = push.length();

    push.with_y(push.y.max(Self::LEAST_LIFT * speed)).normalize_or(Vec3::Y) * speed
  }

  /// Returns the velocity change `hit` gives a body of `mass`.
  fn get_push(hit: &Hit, mass: f32) -> Vec3 {
    hit.direction * (hit.impulse / mass).min(Self::MOST_SPEED)
  }

  /// Returns whether a hit of `kind` stops an actor on its feet.
  fn is_stopping(kind: HitKind) -> bool {
    matches!(kind, HitKind::Burn | HitKind::Shock | HitKind::Strike | HitKind::Wound)
  }
}
