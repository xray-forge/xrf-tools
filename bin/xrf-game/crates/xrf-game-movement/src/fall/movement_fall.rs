use xrf_error::XrfResult;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerSettings;

use crate::event::movement_event::MovementEvent;
use crate::event::movement_landing::MovementLanding;
use crate::event::mover_event::MoverEvent;
use crate::fall::fall_mode::FallMode;
use crate::fall::fall_state::FallState;
use crate::fall::fall_step::FallStep;
use crate::fall::hop::Hop;
use crate::floor::nav_floor::NavFloor;
use crate::floor::nav_floor_location::NavFloorLocation;
use crate::mode::movement_mode::MovementMode;
use crate::movement::Movement;
use crate::movement_context::MovementContext;
use crate::mover::Mover;

impl Movement {
  /// Metres over or under the AI map's floor at which one that landed steps onto it, as the map and the level's faces
  /// differ by centimetres and a crate's edge by more.
  pub(crate) const LANDING_STEP: f32 = 0.3;

  /// Seconds one that landed on what the map does not cover stands there before it hops down.
  pub(crate) const PERCH_TIME: f32 = 0.3;

  /// Falls the context's creature through the physics world, off the AI map from the step that takes its launch until
  /// ground holds it. It then walks on from the map's floor there, or stands a moment on what it landed on and hops
  /// down to the map. Meanwhile its record keeps the node it left.
  pub(crate) fn step_fall(time: &LoopTime, mut context: MovementContext<'_>) -> XrfResult<()> {
    let MovementContext { id, heading, .. } = context;
    let place: ObjectPlace = Self::get_place(context.objects, id)?;
    let place: ObjectPlace = ObjectPlace {
      direction: heading.turn_angles(place.direction),
      ..place
    };
    let seconds: f32 = time.step.as_secs_f32();
    let launch: Option<Vec3> = context.mover.launch.take();
    let Some(character) = context.character else {
      Self::walk_on(context.mover, Vec3::ZERO);

      return Ok(());
    };
    let start: Vec3 = if context.mover.mode == MovementMode::Falling {
      place.position
    } else {
      context.mover.fall = FallState::begin(place.position);
      context.mover.mode = MovementMode::Falling;

      FallMode::find_start(context.physics, place.position)?
    };

    match launch {
      // Thrown again, it falls anew, wherever it stood.
      Some(launch) => {
        context.mover.velocity += launch;
        context.mover.fall.perch = 0.0;
        context.mover.fall.hops = 0;
      }
      None if context.mover.fall.perch > 0.0 => {
        context.mover.fall.perch -= seconds;

        if context.mover.fall.perch > 0.0 {
          context.objects.move_to(id, place);

          return Ok(());
        }

        context.mover.fall.perch = 0.0;

        if !Self::hop(&mut context, &character, place.position)? {
          Self::stand(&mut context, place);

          return Ok(());
        }
      }
      None => {}
    }

    let FallStep {
      velocity,
      impact,
      is_landed,
      after,
    } = FallMode::step(context.physics, &character, start, context.mover.velocity, seconds)?;
    let fallen: ObjectPlace = ObjectPlace {
      position: after.feet,
      ..place
    };

    if Self::is_out_of_level(context.physics, after.feet) {
      // The hole it fell through is a gap in the level's collision, worth finding.
      log::warn!("Creature {id} fell out of the level at {}", place.position);
      context.objects.teleport_to(
        id,
        ObjectPlace {
          position: context.mover.fall.left,
          ..place
        },
        TeleportCause::Recovery,
      );
      Self::walk_on(context.mover, Vec3::ZERO);

      return Ok(());
    }

    if !is_landed {
      context.mover.velocity = velocity;
      context.objects.move_to(id, fallen);

      return Ok(());
    }

    context.events.push(MoverEvent {
      mover: id,
      event: MovementEvent::Landing(MovementLanding {
        feet: after.feet,
        material: after.get_contact_material(),
        speed: impact,
        crash: None,
      }),
    });

    let is_on_map: bool = Self::find_landing(context.floor, after.feet)
      .is_some_and(|ground| (ground.position.y - after.feet.y).abs() <= Self::LANDING_STEP);

    if is_on_map {
      Self::stand(&mut context, fallen);
      // It walks on at the speed it landed with, and slows down as its controller asks.
      context.mover.velocity = velocity.with_y(0.0);
    } else {
      context.mover.velocity = Vec3::ZERO;
      context.mover.fall.perch = Self::PERCH_TIME;
      context.objects.move_to(id, fallen);
    }

    Ok(())
  }

  /// Hops the context's creature, standing at `feet`, toward the map; `false` where it tried enough or has nowhere to.
  fn hop(context: &mut MovementContext<'_>, character: &CharacterControllerSettings, feet: Vec3) -> XrfResult<bool> {
    let attempt: u32 = context.mover.fall.hops;
    let Some(floor) = context.floor.filter(|_| attempt < Hop::MOST) else {
      return Ok(false);
    };
    let Some(velocity) = Hop::find(context.physics, character, floor, feet, attempt)? else {
      return Ok(false);
    };

    context.mover.velocity = velocity;
    context.mover.fall.hops += 1;

    Ok(true)
  }

  /// Ends the fall of the context's creature at `place`: on the map's floor there, or where it is off the map, where
  /// its ways fail.
  fn stand(context: &mut MovementContext<'_>, place: ObjectPlace) {
    let ground: Option<NavFloorLocation> = Self::find_landing(context.floor, place.position);

    context.objects.move_to(
      context.id,
      ObjectPlace {
        position: ground.map_or(place.position, |ground| ground.position),
        level_vertex: ground.map_or(place.level_vertex, |ground| Some(ground.level_vertex)),
        ..place
      },
    );
    Self::walk_on(context.mover, Vec3::ZERO);
  }

  /// Returns where one landed at `feet` stands on `floor`.
  pub(crate) fn find_landing(floor: Option<&dyn NavFloor>, feet: Vec3) -> Option<NavFloorLocation> {
    floor.and_then(|floor| floor.find_landing(feet))
  }

  /// Ends `mover`'s fall: it walks the AI map from now on, going at `velocity`.
  fn walk_on(mover: &mut Mover, velocity: Vec3) {
    mover.mode = MovementMode::NavWalk;
    mover.velocity = velocity;
    mover.fall = FallState::default();
  }

  /// Stands creature `id`, gone while `mover` fell, back where it left the map: nothing falls offline, and online again
  /// it walks.
  pub(crate) fn end_fall(id: ObjectId, mover: &Mover, objects: &mut ObjectRegistry) {
    if matches!(mover.mode, MovementMode::Falling | MovementMode::Down)
      && let Some(place) = objects.get_place(id)
    {
      objects.move_to(
        id,
        ObjectPlace {
          position: mover.fall.left,
          ..place
        },
      );
    }
  }
}
