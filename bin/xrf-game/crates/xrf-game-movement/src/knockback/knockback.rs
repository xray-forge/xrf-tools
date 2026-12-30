use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_contract::Hit;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsWorld, RagdollShape};

use crate::knockback::body_build::BodyBuild;
use crate::knockback::knockback_context::KnockbackContext;
use crate::knockback::knockback_rule::KnockbackRule;
use crate::knockback::push::hit_push::HitPush;
use crate::knockdown::blow::Blow;
use crate::knockdown::knockdown_context::KnockdownContext;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::state::knockdown::Knockdown;
use crate::mode::movement_mode::MovementMode;

/// Moves bodies by the hits they take, each adding its impulse over the body's mass to the velocity.
///
/// The [`KnockbackRule`] of a hit's damage type decides whether it stops the player, and from which speeds it shoves a
/// body or knocks it down. X-Ray moves its actor alone (`CPHMovementControl::ApplyHit`); here other creatures move too,
/// and the dead fall as what killed them struck.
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

  /// Most speed in m/s a hit gives a creature that got up lately.
  pub const MOST_STEADY_SPEED: f32 = 3.0;

  /// Seconds X-Ray pushes an actor for, with no ground holding its feet (`CPHMovementControl::ApplyImpulse`).
  const ACTOR_PUSH_TIME: f32 = 0.3;

  /// Least upward share of a throw, as one along the ground would end where it began.
  const LEAST_LIFT: f32 = 0.3;

  /// Most speed in m/s a hit adds to a falling body it does not knock down again.
  const MOST_FALLING_SPEED: f32 = 1.0;

  /// Applies the context's hits to their targets, then knocks down the creatures in `asked` and every dead one that has
  /// not fallen.
  ///
  /// Of the hits that push a target, only the hardest throws it, so a shot's several pellets throw no harder than one.
  ///
  /// # Errors
  ///
  /// Returns an error when a creature struck has no record, or the physics world refuses to remove its character.
  pub fn step(mut context: KnockbackContext<'_>) -> XrfResult {
    let mut hardest: BTreeMap<ObjectId, (&Hit, HitPush)> = BTreeMap::new();

    for hit in context.hits {
      let KnockbackRule { push, stops_player } = (context.get_rule)(hit.damage_type);

      if stops_player && !Knockdowns::is_dead(context.knockdown.objects, hit.target) {
        Self::stop_player(&mut context.knockdown, hit.target);
      }

      if push == HitPush::None {
        continue;
      }

      let hardest: &mut (&Hit, HitPush) = hardest.entry(hit.target).or_insert((hit, push));

      if hit.impulse > hardest.0.impulse {
        *hardest = (hit, push);
      }
    }

    for (id, (hit, push)) in &hardest {
      if !Knockdowns::is_dead(context.knockdown.objects, *id) {
        Self::strike(&mut context, *id, hit, push)?;
      } else if push.throws_fallen() && context.knockdown.knockdowns.contains(*id) {
        Self::throw_again(&mut context, *id, hit, push)?;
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

  /// Stops creature `id` when it is a player, moved by keys, that walks on the ground.
  fn stop_player(knockdown: &mut KnockdownContext<'_>, id: ObjectId) {
    let is_on_ground: bool = knockdown.bodies.get(id).is_some_and(|body| body.walk.is_on_ground());

    if is_on_ground
      && let Some(mut mover) = knockdown.movers.get_mut(id, knockdown.time.tick)
      && mover.mode == MovementMode::Walk
      && mover.velocity != Vec3::ZERO
    {
      mover.velocity = Vec3::ZERO;
    }
  }

  /// Knocks living creature `id` down by `hit` of the rule `push`, or shoves it when the hit is too weak, the creature
  /// still steady, or a fall impossible.
  fn strike(context: &mut KnockbackContext<'_>, id: ObjectId, hit: &Hit, push: &HitPush) -> XrfResult {
    let Some(mover) = context.knockdown.movers.get(id) else {
      return Ok(());
    };
    let (mode, is_steady): (MovementMode, bool) = (mover.mode, context.knockdown.time.tick < mover.steady_until);

    if mode == MovementMode::Down {
      return Self::throw_again(context, id, hit, push);
    }

    let build: BodyBuild = Self::get_build(context, id);
    let change: Vec3 = Self::get_change(hit, build.mass);
    let is_player: bool = context.knockdown.bodies.contains(id);
    // A crash pushes nowhere, so it moves nobody even by a rule whose least speed is 0.
    let is_hard_enough =
      |least: Option<f32>| change != Vec3::ZERO && least.is_some_and(|least| change.length() >= least);

    if !is_steady && is_hard_enough(push.find_knockdown_speed(&build, is_player)) {
      let blow: Blow = Blow {
        change: Self::lift(change),
        struck: Self::find_struck(context, id, hit),
      };

      if Knockdowns::begin(&mut context.knockdown, id, blow)? {
        return Ok(());
      }
    }

    if !is_hard_enough(push.find_shove_speed(is_player)) {
      return Ok(());
    }

    let shove: Vec3 = match context.knockdown.bodies.get(id) {
      Some(_) if mode == MovementMode::Fly => return Ok(()),
      Some(body) => Self::lift_player(change, body.walk.is_on_ground()),
      None => Self::lift(change),
    };
    let shove: Vec3 = if is_steady {
      shove.clamp_length_max(Self::MOST_STEADY_SPEED)
    } else {
      shove
    };

    if let Some(mut mover) = context.knockdown.movers.get_mut(id, context.knockdown.time.tick) {
      mover.launch(shove);
    }

    Ok(())
  }

  /// Applies `hit` of the rule `push` to creature `id`, which is down.
  ///
  /// A hard enough push that throws the fallen throws the living once more and the dead each time. Any other only moves
  /// a body that still falls.
  fn throw_again(context: &mut KnockbackContext<'_>, id: ObjectId, hit: &Hit, push: &HitPush) -> XrfResult {
    let Some(down) = context.knockdown.knockdowns.get(id) else {
      return Ok(());
    };
    let (is_falling, is_rethrown): (bool, bool) = (down.is_falling(), down.is_rethrown);
    let is_dead: bool = Knockdowns::is_dead(context.knockdown.objects, id);
    let build: BodyBuild = Self::get_build(context, id);
    let change: Vec3 = Self::get_change(hit, build.mass);
    let struck: Option<usize> = Self::find_struck(context, id, hit);

    if push.throws_fallen() && change.length() >= build.knockdown_speed && (is_dead || !is_rethrown) {
      Knockdowns::begin(
        &mut context.knockdown,
        id,
        Blow {
          change: Self::lift(change),
          struck,
        },
      )?;
    } else if is_falling {
      Knockdowns::push(
        &mut context.knockdown,
        id,
        Blow {
          change: change.clamp_length_max(Self::MOST_FALLING_SPEED),
          struck,
        },
      );
    }

    Ok(())
  }

  /// Knocks down the dead that have not fallen yet, each by the hardest of `hits` it took this tick.
  ///
  /// The dead past the part budget play their death motion and fall once there is room.
  fn drop_dead(context: &mut KnockbackContext<'_>, hits: &BTreeMap<ObjectId, (&Hit, HitPush)>) -> XrfResult {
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

      let hit: Option<&(&Hit, HitPush)> = hits.get(&id);
      let change: Vec3 = hit.map_or(Vec3::ZERO, |(hit, push)| {
        let build: BodyBuild = Self::get_build(context, id);

        Self::get_change(hit, build.mass / push.get_fatal_factor(&build))
      });
      let struck: Option<usize> = hit.and_then(|(hit, _)| Self::find_struck(context, id, hit));

      if Knockdowns::begin(&mut context.knockdown, id, Blow { change, struck })? {
        left -= parts;
      }
    }

    Ok(())
  }

  /// Returns the build of creature `id`, a man's when it has no record.
  fn get_build(context: &KnockbackContext<'_>, id: ObjectId) -> BodyBuild {
    (context.get_build)(context.knockdown.objects.get_entity(id))
  }

  /// Returns the ragdoll part of creature `id` that `hit` struck, or `None` for a hit on no bone.
  fn find_struck(context: &KnockbackContext<'_>, id: ObjectId, hit: &Hit) -> Option<usize> {
    (context.find_part)(id, hit.bone.as_deref()?)
  }

  /// Returns `change` with enough lift for a player, moved by keys.
  ///
  /// One on the ground stays in the air as long as X-Ray pushes it, so ground friction takes none of the speed.
  fn lift_player(change: Vec3, is_on_ground: bool) -> Vec3 {
    let lift: f32 = if is_on_ground {
      -PhysicsWorld::GRAVITY.y * Self::ACTOR_PUSH_TIME / 2.0
    } else {
      change.y
    };

    change.with_y(change.y.max(lift))
  }

  /// Returns `change` turned up enough to leave the ground, at the same speed.
  fn lift(change: Vec3) -> Vec3 {
    let speed: f32 = change.length();

    change
      .with_y(change.y.max(Self::LEAST_LIFT * speed))
      .normalize_or(Vec3::Y)
      * speed
  }

  /// Returns the velocity change `hit` gives a body of `mass`.
  fn get_change(hit: &Hit, mass: f32) -> Vec3 {
    hit.direction * (hit.impulse / mass).min(Self::MOST_SPEED)
  }
}
