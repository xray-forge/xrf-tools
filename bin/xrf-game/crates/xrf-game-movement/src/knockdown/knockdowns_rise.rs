use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_contract::MovementHeading;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_physics::RagdollShape;

use crate::character_body::CharacterBody;
use crate::fall::fall_state::FallState;
use crate::knockdown::fallen_eye::FallenEye;
use crate::knockdown::knockdown_context::KnockdownContext;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::stand::stand::Stand;
use crate::knockdown::stand::stand_search::StandSearch;
use crate::knockdown::state::knockdown::Knockdown;
use crate::knockdown::state::knockdown_fall::KnockdownFall;
use crate::knockdown::state::knockdown_rise::KnockdownRise;
use crate::knockdown::state::knockdown_stage::KnockdownStage;
use crate::mode::movement_mode::MovementMode;
use crate::mode::walk_stance::WalkStance;
use crate::movement::Movement;

impl Knockdowns {
  /// Seconds the living lie at rest before they get up.
  const LIE_TIME: f32 = 0.5;

  /// Seconds a creature without room lies before it gets up further off.
  const ROOM_WAIT: f32 = 2.0;

  /// Ticks between two searches for room.
  const LOOK_PERIOD: u64 = 10;

  /// Seconds after getting up in which nothing knocks a creature down again.
  const STEADY_TIME: f32 = 1.0;

  /// Seconds of steadiness for a body moved by keys, longer so that two boars cannot keep its player down for good.
  const ACTOR_STEADY_TIME: f32 = 3.0;

  /// Metres around a body getting up within which bodies lying on it fall again.
  const WAKE_REACH: f32 = 1.0;

  /// Starts the rise of the living that lay long enough and have room, and ends the rises that are over.
  pub(crate) fn raise(context: &mut KnockdownContext<'_>) -> XrfResult {
    let seconds: f32 = context.time.step.as_secs_f32();
    let down: Vec<(ObjectId, KnockdownStage)> = Self::iter_online(context.knockdowns, context.objects)
      .filter(|(id, down)| !down.is_falling() && !Self::is_dead(context.objects, *id))
      .map(|(id, down)| (id, down.stage.clone()))
      .collect();

    for (id, stage) in down {
      match stage {
        KnockdownStage::Falling(_) => {}
        KnockdownStage::Lying { since } => {
          let ticks: u64 = context.time.tick.saturating_sub(since);
          let lain: f32 = ticks as f32 * seconds;

          if lain >= Self::LIE_TIME
            && ticks.is_multiple_of(Self::LOOK_PERIOD)
            && let Some(search) = StandSearch::new(context, id)
            && let Some(stand) = search.find(lain >= Self::ROOM_WAIT)?
          {
            Self::begin_rise(context, id, stand)?;
          }
        }
        KnockdownStage::Rising(rise) if context.time.tick >= rise.until => Self::end_rise(context, id)?,
        KnockdownStage::Rising(rise) => {
          let left: f32 = rise.until.saturating_sub(context.time.tick) as f32 * seconds;
          let feet: Vec3 = Movement::get_place(context.objects, id)?.position;

          if let Some(mut body) = context.bodies.get_mut(id, context.time.tick) {
            let eye: f32 = context.config.modes.walk.get_eye_height(body.walk.stance);

            FallenEye::rise(&mut body, feet + Vec3::Y * eye, left, seconds);
          }
        }
      }
    }

    Ok(())
  }

  /// Ends the knockdown of each creature whose row has another number of parts than its ragdoll, as when its visual
  /// changed after a save.
  ///
  /// The living go on from where they lay, and the dead fall anew.
  pub(crate) fn let_go_unfit(context: &mut KnockdownContext<'_>) -> XrfResult {
    let unfit: Vec<ObjectId> = Self::iter_online(context.knockdowns, context.objects)
      .filter(|(id, down)| {
        context
          .ragdolls
          .find_ragdoll(*id)
          .is_some_and(|shape| shape.count_parts() != down.parts.len())
      })
      .map(|(id, _)| id)
      .collect();

    for id in unfit {
      log::warn!("Object {id} was saved off its feet with another body than it has now, so it stands");
      Self::end_rise(context, id)?;
    }

    Ok(())
  }

  /// Returns whether a living creature at rest since tick `since` has already searched for room once and found none at
  /// `time`.
  pub fn is_pinned(since: u64, time: &LoopTime) -> bool {
    time.tick.saturating_sub(since) as f32 * time.step.as_secs_f32()
      > Self::LIE_TIME + Self::LOOK_PERIOD as f32 * time.step.as_secs_f32()
  }

  /// Returns whether `id` is a dead creature; one without a condition counts as alive.
  pub(crate) fn is_dead(objects: &ObjectRegistry, id: ObjectId) -> bool {
    objects.get_creatures().contains(id) && !objects.is_alive(id)
  }

  /// Starts the rise of creature `id` at `stand` and drops the bodies that lay on it.
  fn begin_rise(context: &mut KnockdownContext<'_>, id: ObjectId, stand: Stand) -> XrfResult {
    let Stand {
      get_up,
      feet,
      level_vertex,
      stance,
    } = stand;
    let place: ObjectPlace = Movement::get_place(context.objects, id)?;
    let heading: MovementHeading = MovementHeading {
      yaw: get_up.yaw,
      pitch: 0.0,
    };
    let is_actor: bool = context.bodies.contains(id);

    context.objects.move_to(
      id,
      ObjectPlace {
        position: feet,
        direction: if is_actor {
          place.direction
        } else {
          heading.turn_angles(place.direction)
        },
        level_vertex: level_vertex.or(place.level_vertex),
        ..place
      },
    );

    if let Some(mut body) = context.bodies.get_mut(id, context.time.tick) {
      body.walk.stance = stance;
    }

    if let Some(mut down) = context.knockdowns.get_mut(id, context.time.tick) {
      down.stage = KnockdownStage::Rising(KnockdownRise {
        since: context.time.tick,
        until: context.time.tick + Self::count_ticks(context.time.step, get_up.seconds),
        motion: get_up.motion,
      });
    }

    Self::wake(context, id);

    Ok(())
  }

  /// Makes the bodies lying on creature `id` fall again as it gets up, as many as the budget has room for.
  fn wake(context: &mut KnockdownContext<'_>, id: ObjectId) {
    let find_center = |down: &Knockdown, id: ObjectId| {
      let shape: &RagdollShape = context.ragdolls.find_ragdoll(id)?;

      Some(Self::find_center(shape, &down.list_parts()))
    };
    let Some(center) = context.knockdowns.get(id).and_then(|down| find_center(down, id)) else {
      return;
    };
    let mut left: usize = Self::PART_BUDGET.saturating_sub(Self::count_falling(context.knockdowns, context.objects));
    let woken: Vec<ObjectId> = Self::iter_online(context.knockdowns, context.objects)
      .filter(|(other, down)| *other != id && matches!(down.stage, KnockdownStage::Lying { .. }))
      .filter(|(other, down)| {
        find_center(down, *other)
          .is_some_and(|other| other.y > center.y && (other - center).with_y(0.0).length() < Self::WAKE_REACH)
      })
      .filter(|(_, down)| {
        let is_fitting: bool = down.parts.len() <= left;

        if is_fitting {
          left -= down.parts.len();
        }

        is_fitting
      })
      .map(|(other, _)| other)
      .collect();

    for other in woken {
      if let Some(mut down) = context.knockdowns.get_mut(other, context.time.tick) {
        down.stage = KnockdownStage::Falling(KnockdownFall::default());
      }
    }
  }

  /// Ends the rise of creature `id`, which nothing knocks down again for a while.
  ///
  /// A body moved by keys walks on from there. Any other creature walks the AI map, or hops back to it when it stands
  /// off it.
  fn end_rise(context: &mut KnockdownContext<'_>, id: ObjectId) -> XrfResult {
    let feet: Vec3 = Movement::get_place(context.objects, id)?.position;
    let steady: f32;

    context.knockdowns.remove(id);

    if let Some(mut body) = context.bodies.get_mut(id, context.time.tick) {
      let stance: WalkStance = body.walk.stance;

      steady = Self::ACTOR_STEADY_TIME;
      body.rise(context.config, context.physics, feet, stance)?;
    } else {
      steady = Self::STEADY_TIME;
    }

    if let Some(mut mover) = context.movers.get_mut(id, context.time.tick) {
      let is_on_map: bool = context.floor.is_none()
        || Movement::find_landing(context.floor, feet)
          .is_some_and(|node| (node.position.y - feet.y).abs() <= Movement::LANDING_STEP);

      mover.mode = Self::find_standing_mode(context.bodies, id);
      mover.velocity = Vec3::ZERO;
      mover.steady_until = context.time.tick + Self::count_ticks(context.time.step, steady);

      if mover.mode == MovementMode::NavWalk && !is_on_map {
        mover.mode = MovementMode::Falling;
        mover.fall = FallState {
          perch: Movement::PERCH_TIME,
          ..FallState::begin(mover.fall.left)
        };
      } else {
        mover.fall = FallState::default();
      }
    }

    Ok(())
  }

  /// Returns the mode of creature `id` once it stands.
  pub(crate) fn find_standing_mode(bodies: &Store<CharacterBody, Online>, id: ObjectId) -> MovementMode {
    if bodies.contains(id) {
      MovementMode::Walk
    } else {
      MovementMode::NavWalk
    }
  }

  /// Returns the number of ticks in `seconds`, at least one.
  fn count_ticks(step: Duration, seconds: f32) -> u64 {
    ((seconds / step.as_secs_f32()).round() as u64).max(1)
  }
}
