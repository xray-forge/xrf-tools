use xrf_error::XrfResult;
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::glam::Vec3;
use xrf_physics::{FallingRagdoll, PhysicsWorld, RagdollShape, RigidBodyState, StillBody};

use crate::event::movement_crash::MovementCrash;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_landing::MovementLanding;
use crate::event::mover_event::MoverEvent;
use crate::fall::fall_state::FallState;
use crate::knockdown::fallen_eye::FallenEye;
use crate::knockdown::knockdown_context::KnockdownContext;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::state::fallen_part::FallenPart;
use crate::knockdown::state::knockdown_fall::KnockdownFall;
use crate::knockdown::state::knockdown_stage::KnockdownStage;
use crate::movement::Movement;

/// Body falling in this step, with its parts before the step and, once stepped, after it.
struct Fall<'a> {
  id: ObjectId,
  shape: &'a RagdollShape,
  parts: Vec<RigidBodyState>,
  /// Velocity of the whole body before the step, in m/s.
  went: Vec3,
}

impl Knockdowns {
  /// Root mean square speed in m/s of the parts below which a body hardly moves.
  const REST_SPEED: f32 = 0.2;

  /// Seconds a body hardly moves before it lies.
  const REST_TIME: f32 = 0.3;

  /// Most seconds on the ground before a body is laid down as it is, such as one twitching between two stones.
  const MOST_GROUND_TIME: f32 = 5.0;

  /// Most seconds on the ground for a body moved by keys, whose player waits.
  const MOST_ACTOR_GROUND_TIME: f32 = 2.5;

  /// Least change in m/s per tick, gravity aside, to the whole body's velocity that shows it touches something.
  const TOUCH_SPEED: f32 = 0.05;

  /// Least downward speed in m/s at which a body touching the ground again counts as a landing.
  const LANDING_SPEED: f32 = 1.0;

  /// Metres around a falling body's centre within which standing and lying bodies may stop it.
  const REACH: f32 = 4.0;

  /// Metres under a body's centre within which its ground is searched.
  const GROUND_DEPTH: f32 = 1.5;

  /// Steps every falling body for a tick, against the level, standing and lying bodies, and one another.
  pub(crate) fn fall(context: &mut KnockdownContext<'_>, events: &mut Vec<MoverEvent>) -> XrfResult {
    let seconds: f32 = context.time.step.as_secs_f32();
    let mut falls: Vec<Fall<'_>> = Self::iter_online(context.knockdowns, context.objects)
      .filter(|(_, down)| down.is_falling())
      .filter_map(|(id, down)| {
        let shape: &RagdollShape = context.ragdolls.find_ragdoll(id)?;
        let parts: Vec<RigidBodyState> = down.list_parts();

        Some(Fall {
          id,
          shape,
          went: shape.find_velocity(&parts),
          parts,
        })
      })
      .collect();

    if falls.is_empty() {
      return Ok(());
    }

    Self::step_falls(context, &mut falls, seconds)?;

    for fall in &falls {
      events.extend(Self::settle(context, fall)?);
    }

    Ok(())
  }

  /// Moves the bodies of `falls` through the physics world for `seconds`.
  fn step_falls(context: &KnockdownContext<'_>, falls: &mut [Fall<'_>], seconds: f32) -> XrfResult {
    let centers: Vec<Vec3> = falls
      .iter()
      .map(|fall| Self::find_center(fall.shape, &fall.parts))
      .collect();
    let is_near = |point: Vec3| {
      centers
        .iter()
        .any(|center| center.distance_squared(point) <= Self::REACH * Self::REACH)
    };
    let lying: Vec<(&RagdollShape, Vec<RigidBodyState>)> = Self::iter_online(context.knockdowns, context.objects)
      .filter(|(_, down)| {
        matches!(down.stage, KnockdownStage::Lying { .. })
          && down.parts.first().is_some_and(|part| is_near(part.position))
      })
      .filter_map(|(id, down)| Some((context.ragdolls.find_ragdoll(id)?, down.list_parts())))
      .collect();
    let mut still: Vec<StillBody<'_>> = context.ragdolls.list_still(context.objects, &centers, Self::REACH);

    still.extend(lying.iter().flat_map(|(shape, parts)| shape.iter_still(parts)));

    let mut falling: Vec<FallingRagdoll<'_>> = falls
      .iter_mut()
      .map(|fall| FallingRagdoll {
        shape: fall.shape,
        parts: &mut fall.parts,
      })
      .collect();

    context.physics.step_ragdolls(seconds, &mut falling, &still)
  }

  /// Applies the end of the tick to the creature of `fall` and returns its landing, if it met the ground.
  ///
  /// The record and the eye follow the body, which lies once at rest.
  fn settle(context: &mut KnockdownContext<'_>, fall: &Fall<'_>) -> XrfResult<Option<MoverEvent>> {
    let Fall { id, shape, parts, went } = fall;
    let (id, went): (ObjectId, Vec3) = (*id, *went);
    let seconds: f32 = context.time.step.as_secs_f32();
    let place: ObjectPlace = Movement::get_place(context.objects, id)?;
    let center: Vec3 = Self::find_center(shape, parts);
    let feet: Vec3 = Self::find_feet(shape, parts);
    let goes: Vec3 = shape.find_velocity(parts);

    if !PhysicsWorld::is_in_frame(center) || Movement::is_out_of_level(context.physics, feet) {
      // The hole it fell through is a gap in the level's collision, worth finding.
      log::warn!("The body of creature {id} fell out of the level at {}", place.position);
      Self::recover(context, id, place);

      return Ok(None);
    }

    let Some(mut down) = context.knockdowns.get_mut(id, context.time.tick) else {
      return Ok(None);
    };
    let KnockdownStage::Falling(before) = down.stage else {
      return Ok(None);
    };
    let is_touching: bool = (goes - went - PhysicsWorld::GRAVITY * seconds).length() > Self::TOUCH_SPEED;
    let speed: f32 = (parts
      .iter()
      .map(|part| part.linear_velocity.length_squared())
      .sum::<f32>()
      / parts.len().max(1) as f32)
      .sqrt();
    let after: KnockdownFall = KnockdownFall {
      calm: if speed < Self::REST_SPEED {
        before.calm + seconds
      } else {
        0.0
      },
      grounded: before.grounded + if is_touching { seconds } else { 0.0 },
      is_airborne: !is_touching,
    };
    let is_landing: bool = before.is_airborne && is_touching && went.y < -Self::LANDING_SPEED;
    let is_actor: bool = context.bodies.contains(id);
    let most: f32 = if is_actor {
      Self::MOST_ACTOR_GROUND_TIME
    } else {
      Self::MOST_GROUND_TIME
    };
    let is_at_rest: bool = after.calm >= Self::REST_TIME || after.grounded >= most;

    down.parts = parts.iter().copied().map(FallenPart::from).collect();
    down.stage = if is_at_rest {
      KnockdownStage::Lying {
        since: context.time.tick,
      }
    } else {
      KnockdownStage::Falling(after)
    };

    if is_at_rest {
      for part in &mut down.parts {
        part.velocity = Vec3::ZERO;
        part.spin = Vec3::ZERO;
      }
    }

    context.objects.move_to(
      id,
      ObjectPlace {
        position: feet,
        ..place
      },
    );

    if let Some(mut mover) = context.movers.get_mut(id, context.time.tick) {
      mover.velocity = if is_at_rest { Vec3::ZERO } else { goes };
    }

    if let Some(mut body) = context.bodies.get_mut(id, context.time.tick) {
      FallenEye::follow(&mut body, context.physics, center, seconds)?;
    }

    is_landing
      .then(|| Self::find_landing_event(context, fall, center))
      .transpose()
  }

  /// Returns the landing of the body of `fall`, now about `center`. It hurts a body moved by keys as a landing on its
  /// feet would.
  fn find_landing_event(context: &KnockdownContext<'_>, fall: &Fall<'_>, center: Vec3) -> XrfResult<MoverEvent> {
    let Fall { id, went, .. } = *fall;
    let material: Option<u16> = context
      .physics
      .cast_level_ray(center, Vec3::NEG_Y * Self::GROUND_DEPTH)?
      .first()
      .map(|face| face.material);
    let speed: f32 = -went.y;
    let crash: Option<MovementCrash> = context
      .config
      .modes
      .walk
      .get_crash(speed, went.with_y(0.0).length(), material, &context.config.materials)
      .filter(|_| context.bodies.contains(id));

    Ok(MoverEvent {
      mover: id,
      event: MovementEvent::Landing(MovementLanding {
        feet: center,
        material,
        speed,
        crash,
      }),
    })
  }

  /// Ends the fall of creature `id`, which left the level, where it was knocked down: the living stand there, and the
  /// dead lie there as they fell.
  fn recover(context: &mut KnockdownContext<'_>, id: ObjectId, place: ObjectPlace) {
    let Some(mut mover) = context.movers.get_mut(id, context.time.tick) else {
      return;
    };
    let left: Vec3 = mover.fall.left;

    mover.velocity = Vec3::ZERO;
    context.objects.teleport_to(
      id,
      ObjectPlace {
        position: left,
        ..place
      },
      TeleportCause::Recovery,
    );

    if !Self::is_dead(context.objects, id) {
      mover.fall = FallState::default();
      mover.mode = Self::find_standing_mode(context.bodies, id);
      context.knockdowns.remove(id);

      if let Some(mut body) = context.bodies.get_mut(id, context.time.tick) {
        body.stand_at(context.config, left);
      }
    } else if let Some(mut down) = context.knockdowns.get_mut(id, context.time.tick) {
      let shift: Vec3 = left - place.position;

      for part in &mut down.parts {
        *part = FallenPart {
          position: part.position + shift,
          velocity: Vec3::ZERO,
          spin: Vec3::ZERO,
          ..*part
        };
      }

      down.stage = KnockdownStage::Lying {
        since: context.time.tick,
      };
    }
  }
}
