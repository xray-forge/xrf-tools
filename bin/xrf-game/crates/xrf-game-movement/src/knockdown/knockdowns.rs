use xrf_error::XrfResult;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry};
use xrf_game_world::{Persistent, Store};
use xrf_math::glam::Vec3;
use xrf_physics::{RagdollShape, RigidBodyState};

use crate::event::mover_event::MoverEvent;
use crate::fall::fall_state::FallState;
use crate::knockdown::blow::Blow;
use crate::knockdown::knockdown_context::KnockdownContext;
use crate::knockdown::state::fallen_part::FallenPart;
use crate::knockdown::state::knockdown::Knockdown;
use crate::knockdown::state::knockdown_fall::KnockdownFall;
use crate::knockdown::state::knockdown_stage::KnockdownStage;
use crate::mode::movement_mode::MovementMode;
use crate::mode::walk_state::WalkState;
use crate::movement::Movement;
use crate::mover::Mover;

/// Knocked down bodies. A body thrown off its feet, or dead, falls as a ragdoll until it lies still, and the living
/// then get up.
///
/// The [`Knockdown`] row alone holds the state of every part, so a fall continues from a save unchanged. At most
/// [`Self::PART_BUDGET`] parts fall at once, because falls are costly: past it the living are thrown on their feet and
/// the dead wait.
#[derive(Clone, Copy, Debug)]
pub struct Knockdowns;

impl Knockdowns {
  /// Most ragdoll parts that fall in a tick, about 23 people's.
  pub const PART_BUDGET: usize = 256;

  /// Knocks creature `id` down by `blow`, throwing one already down again from how it lies.
  ///
  /// Returns `false`, changing nothing, for a creature without a ragdoll or a mover, one flying, or one past the
  /// budget.
  ///
  /// # Errors
  ///
  /// Returns an error when the creature has no record, or the physics world refuses to remove its character.
  pub fn begin(context: &mut KnockdownContext<'_>, id: ObjectId, blow: Blow) -> XrfResult<bool> {
    let place: ObjectPlace = Movement::get_place(context.objects, id)?;
    let Some(shape) = context.ragdolls.find_ragdoll(id) else {
      return Ok(false);
    };
    let Some(mut mover) = context
      .movers
      .get_mut(id, context.time.tick)
      .filter(|mover| mover.mode != MovementMode::Fly)
    else {
      return Ok(false);
    };
    let down: Option<&Knockdown> = context.knockdowns.get(id);

    if !down.is_some_and(Knockdown::is_falling)
      && Self::count_falling(context.knockdowns, context.objects) + shape.count_parts() > Self::PART_BUDGET
    {
      return Ok(false);
    }

    let mut parts: Vec<RigidBodyState> = match down {
      Some(down) if !down.is_rising() => down.list_parts(),
      _ => {
        let rise: f32 = context.bodies.get(id).map_or(0.0, |body| body.walk.fall);
        let mut parts: Vec<RigidBodyState> = context.ragdolls.find_parts(context.objects, id, down);

        for part in &mut parts {
          part.linear_velocity += mover.velocity + Vec3::Y * rise;
        }

        parts
      }
    };

    shape.throw(&mut parts, blow.change, blow.struck);

    let is_rethrown: bool = down.is_some();
    let velocity: Vec3 = shape.find_velocity(&parts);

    Self::lay_down(&mut mover, place.position, velocity);

    if let Some(mut body) = context.bodies.get_mut(id, context.time.tick)
      && let Some(character) = body.walk.character.take()
    {
      context.physics.remove_character(character)?;
      body.walk = WalkState {
        lean_roll: body.walk.lean_roll,
        ..WalkState::default()
      };
    }

    context.knockdowns.insert(
      id,
      Knockdown {
        parts: parts.into_iter().map(FallenPart::from).collect(),
        stage: KnockdownStage::Falling(KnockdownFall::default()),
        is_rethrown,
      },
      context.time.tick,
    );

    Ok(true)
  }

  /// Applies `blow` to the falling body of creature `id` without starting its fall again.
  pub(crate) fn push(context: &mut KnockdownContext<'_>, id: ObjectId, blow: Blow) {
    if let Some(shape) = context.ragdolls.find_ragdoll(id)
      && let Some(mut down) = context.knockdowns.get_mut(id, context.time.tick)
    {
      let mut parts: Vec<RigidBodyState> = down.list_parts();

      shape.throw(&mut parts, blow.change, blow.struck);
      down.parts = parts.into_iter().map(FallenPart::from).collect();
    }
  }

  /// Steps every falling body and sends landings to `events`, lays down those at rest, and raises the living that lay
  /// long enough.
  ///
  /// A row whose parts no longer match its creature's ragdoll is ended first.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses a body or a character standing up.
  pub fn step(context: &mut KnockdownContext<'_>, events: &mut Vec<MoverEvent>) -> XrfResult {
    Self::let_go_unfit(context)?;
    Self::fall(context, events)?;

    Self::raise(context)
  }

  /// Ends the knockdown of creature `id`, which the caller places elsewhere: by a pose, in flight or in another level.
  pub fn end(knockdowns: &mut Store<Knockdown, Persistent>, mover: &mut Mover, id: ObjectId) {
    if knockdowns.remove(id).is_some() {
      mover.mode = MovementMode::Walk;
      mover.velocity = Vec3::ZERO;
      mover.fall = FallState::default();
    }
  }

  /// Puts `mover` down at `velocity`, keeping `left` as its return place unless it was falling or down already.
  fn lay_down(mover: &mut Mover, left: Vec3, velocity: Vec3) {
    if !matches!(mover.mode, MovementMode::Falling | MovementMode::Down) {
      mover.fall = FallState::begin(left);
    }

    mover.mode = MovementMode::Down;
    mover.velocity = velocity;
    mover.launch = None;
  }

  /// Returns the number of ragdoll parts falling now.
  pub fn count_falling(knockdowns: &Store<Knockdown, Persistent>, objects: &ObjectRegistry) -> usize {
    Self::iter_online(knockdowns, objects)
      .filter(|(_, down)| down.is_falling())
      .map(|(_, down)| down.parts.len())
      .sum()
  }

  /// Returns the knockdowns of online creatures in id order. The offline dead lie as they are.
  pub(crate) fn iter_online<'a>(
    knockdowns: &'a Store<Knockdown, Persistent>,
    objects: &'a ObjectRegistry,
  ) -> impl Iterator<Item = (ObjectId, &'a Knockdown)> {
    knockdowns.iter().filter(|(id, _)| objects.is_online(*id))
  }

  /// Returns the record position of a body lying as `parts`: under its mass centre, at the height of its lowest part.
  pub(crate) fn find_feet(shape: &RagdollShape, parts: &[RigidBodyState]) -> Vec3 {
    let lowest: f32 = parts.iter().map(|part| part.position.y).fold(f32::INFINITY, f32::min);

    Self::find_center(shape, parts).with_y(lowest)
  }

  pub(crate) fn find_center(shape: &RagdollShape, parts: &[RigidBodyState]) -> Vec3 {
    shape.find_center(parts.iter().map(RigidBodyState::get_place))
  }
}
