use xrf_error::{XrfError, XrfResult};
use xrf_game_contract::MovementInputState;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectLifecycle, ObjectPlace, ObjectRegistry, TeleportCause};
use xrf_game_world::{Online, Persistent, Store};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_camera::MovementCamera;
use crate::character_body::CharacterBody;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_step::MovementStep;
use crate::event::mover_event::MoverEvent;
use crate::knockdown::knockdowns::Knockdowns;
use crate::knockdown::state::knockdown::Knockdown;
use crate::mode::movement_mode::MovementMode;
use crate::mode::nav_walk_mode::NavWalkMode;
use crate::mode::walk_context::WalkContext;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement_config::MovementConfig;
use crate::movement_context::MovementContext;
use crate::mover::Mover;

/// Movement rules of creatures, which move each mover row as its controller asks.
///
/// A creature flies or walks in the physics world by keys, or walks the level's AI map at a velocity and falls through
/// the physics world once launched off it. The rules keep no state: a step reads the game's `MovementConfig` and writes
/// the mover, its body, the physics world and the registry.
///
/// The registry counts teleports of a record. A step makes one for a pose or a recovery, and the game for a new game or
/// a level entry.
#[derive(Clone, Copy, Debug)]
pub struct Movement;

impl Movement {
  /// Depth in metres below the level's lowest face at which a falling creature has left the level.
  const FALL_OUT_DEPTH: f32 = 10.0;

  /// Moves the context's mover one step in its mode, facing the context's heading, after taking any pending launch.
  ///
  /// # Errors
  ///
  /// Returns an error when the creature has no record or, moved by keys, no body, or when the physics world refuses the
  /// actor or its move.
  pub fn step(time: &LoopTime, context: MovementContext<'_>) -> XrfResult<()> {
    match context.mover.mode {
      MovementMode::Fly | MovementMode::Walk => Self::step_character(time, context),
      MovementMode::NavWalk if context.mover.launch.is_none() => Self::step_nav_walk(time, context),
      MovementMode::NavWalk | MovementMode::Falling => Self::step_fall(time, context),
      MovementMode::Down => {
        Self::face_fallen(context);

        Ok(())
      }
    }
  }

  /// Turns the eye of the context's creature, which is down, by its controller, and drops any launch.
  fn face_fallen(context: MovementContext<'_>) {
    context.mover.launch = None;

    if let Some(body) = context.body {
      body.camera = MovementCamera::facing(body.camera.position, context.heading);
    }
  }

  /// Returns whether `feet` lie so far below the level's lowest face that nothing can stop the fall.
  pub(crate) fn is_out_of_level(physics: &PhysicsWorld, feet: Vec3) -> bool {
    physics
      .get_level_bounds()
      .is_some_and(|bounds| feet.y < bounds.min.y - Self::FALL_OUT_DEPTH)
  }

  /// Walks the context's creature on the AI map at the requested velocity, moving its record when its place or heading
  /// changes.
  fn step_nav_walk(
    time: &LoopTime,
    MovementContext {
      id,
      mover,
      input,
      heading,
      floor,
      objects,
      ..
    }: MovementContext<'_>,
  ) -> XrfResult<()> {
    let place: ObjectPlace = Self::get_place(objects, id)?;
    let seconds: f32 = time.step.as_secs_f32();
    let walked: ObjectPlace = NavWalkMode::walk(place, input.get_velocity() * seconds, floor);
    let faced: ObjectPlace = ObjectPlace {
      direction: heading.turn_angles(place.direction),
      ..walked
    };

    // Actual velocity, which the floor may have cut short.
    mover.velocity = (walked.position - place.position) / seconds;

    if faced != place {
      objects.move_to(id, faced);
    }

    Ok(())
  }

  /// Moves the context's body by the held keys and its record to the feet.
  ///
  /// Flying removes any walking actor. Walking creates one when missing or after a pose. An actor fallen out of the
  /// level is placed back where it last stood on ground, or held where it is when it never did.
  ///
  /// The record is teleported after a pose or a recovery, else moved. A jump or a landing is emitted before a completed
  /// stride.
  fn step_character(time: &LoopTime, context: MovementContext<'_>) -> XrfResult<()> {
    let MovementContext {
      config,
      id,
      mover,
      body,
      input,
      heading,
      capabilities,
      character: _,
      physics,
      ladders,
      floor,
      objects,
      time_factor,
      events,
      exertion,
    } = context;
    let body: &mut CharacterBody =
      body.ok_or_else(|| XrfError::internal(format!("the game holds no body of {id}, moved by keys")))?;
    let input: &MovementInputState = &input.get_keys();
    let mut walk_events: Vec<MovementEvent> = Vec::new();

    let launch: Option<Vec3> = mover.launch.take();

    body.camera = MovementCamera::facing(body.camera.position, heading);
    body.sprint.take_presses(input);

    if mover.mode == MovementMode::Fly {
      if let Some(character) = body.walk.character.take() {
        physics.remove_character(character)?;
      }

      body.walk = WalkState::default();
      mover.velocity = Vec3::ZERO;
      config.modes.fly.step(&mut body.camera, input, time.step);
    } else {
      // Nothing lies below the level's lowest face to stop a fall, and the physics world has a bounded frame.
      let is_out_of_level: bool = body.walk.character.is_held() && Self::is_out_of_level(physics, body.get_feet());

      if is_out_of_level && body.teleport.is_none() {
        match body.walk.ground_feet {
          Some(ground_feet) => {
            let eye: f32 = config.modes.walk.get_eye_height(WalkStance::Standing);

            // The hole it fell through is a gap in the level's collision, worth finding.
            log::warn!(
              "The actor fell out of the level at {}, standing it back at {ground_feet}",
              body.get_feet()
            );
            body.place(
              MovementCamera::facing(ground_feet + Vec3::Y * eye, heading),
              TeleportCause::Recovery,
            );
          }
          None => {
            Self::hold_out_of_level(mover, body);

            return Ok(());
          }
        }
      }

      // The walking step reads the camera back from the actor's feet, so a placed camera needs a new actor: removed
      // here and created under the camera below, with no stride across the gap.
      if body.teleport.is_some()
        && let Some(character) = body.walk.character.take()
      {
        physics.remove_character(character)?;
        body.walk = WalkState::default();
        body.strides = WalkStrides::default();
      }

      if let Some(launch) = launch {
        mover.velocity += launch.with_y(0.0);
        body.walk.launch(launch.y);
      }

      config.modes.walk.step(
        &mut body.camera,
        input,
        &mut body.walk,
        WalkContext {
          velocity: &mut mover.velocity,
          sprint: &mut body.sprint,
          physics,
          ladders,
          capabilities,
          step: time.step,
          time_factor,
          materials: &config.materials,
          events: &mut walk_events,
          exertion,
        },
      )?;
    }

    let stride: Option<MovementStep> = body.strides.take(body.walk.footing.as_ref());
    let teleport: Option<TeleportCause> = body.teleport.take();
    let feet: Vec3 = body.get_feet();
    let left: ObjectPlace = Self::get_place(objects, id)?;
    // Only ground or a pose changes the node, as a jump could reach the floor above.
    let is_placed: bool = teleport.is_some() || body.walk.is_on_ground();
    // Movement does not track the graph vertex or the level, so the record keeps those the game teleported it to. Off
    // the map it keeps the node it left.
    let place: ObjectPlace = ObjectPlace {
      position: feet,
      level_vertex: floor
        .filter(|_| is_placed)
        .and_then(|floor| floor.find_standing(feet))
        .map_or(left.level_vertex, |ground| Some(ground.level_vertex)),
      ..left
    };

    // todo: write the creature's facing into its record, in the spawn's angles, once a save or a system reads it.
    match teleport {
      Some(cause) => objects.teleport_to(id, place, cause),
      None => objects.move_to(id, place),
    };

    events.extend(
      walk_events
        .into_iter()
        .chain(stride.map(MovementEvent::Step))
        .map(|event| MoverEvent { mover: id, event }),
    );

    Ok(())
  }

  /// Returns the place of mover `id`'s record.
  pub(crate) fn get_place(objects: &ObjectRegistry, id: ObjectId) -> XrfResult<ObjectPlace> {
    objects
      .get_place(id)
      .ok_or_else(|| XrfError::internal(format!("the game holds no record of its mover {id}")))
  }

  /// Removes the movers and bodies of creatures `lifecycle` released or took offline, and their walking actors from the
  /// physics world.
  ///
  /// The living in the air or knocked down go back to where they left the ground, and the dead lie as they are.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses to remove an actor.
  pub fn forget(
    physics: &mut PhysicsWorld,
    objects: &mut ObjectRegistry,
    movers: &mut Store<Mover, Online>,
    bodies: &mut Store<CharacterBody, Online>,
    knockdowns: &mut Store<Knockdown, Persistent>,
    lifecycle: &ObjectLifecycle,
  ) -> XrfResult<()> {
    knockdowns.forget(lifecycle);

    for (id, mover) in movers.extract_forgotten(lifecycle) {
      if !Knockdowns::is_dead(objects, id) {
        knockdowns.remove(id);
        Self::end_fall(id, &mover, objects);
      }
    }

    for (_, body) in bodies.extract_forgotten(lifecycle) {
      if let Some(character) = body.walk.character.get() {
        physics.remove_character(character)?;
      }
    }

    Ok(())
  }

  /// Creates again in `physics` the walking actor of every body a load read back, at its feet and in its stance, so the
  /// walk continues as saved.
  ///
  /// The rows are not stamped as changed, because only the engine's number changes, which no save or digest holds.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses an actor.
  pub fn rebind(
    physics: &mut PhysicsWorld,
    bodies: &mut Store<CharacterBody, Online>,
    config: &MovementConfig,
  ) -> XrfResult<()> {
    for (_, body) in bodies.iter_mut_unstamped() {
      if body.walk.character.is_unbound() {
        // The footing has the exact feet of the last step, while the camera gives them back only to a rounding.
        let feet: Vec3 = body
          .walk
          .footing
          .map_or_else(|| body.get_feet(), |footing| footing.feet);

        config.modes.walk.rebind(&mut body.walk, physics, feet)?;
      }
    }

    Ok(())
  }

  /// Removes every walking actor of `bodies` from `physics`, before a load replaces them.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses to remove an actor.
  pub fn release(physics: &mut PhysicsWorld, bodies: &mut Store<CharacterBody, Online>) -> XrfResult<()> {
    for (_, body) in bodies.iter_mut_unstamped() {
      if let Some(character) = body.walk.character.take() {
        physics.remove_character(character)?;
      }
    }

    Ok(())
  }

  /// Holds an actor that fell out of the level without ever standing on ground where it is, as the engine disables a
  /// character below the level's floor (`PhOutOfBoundaries`).
  ///
  /// Its record stays at the feet of the last step until a pose or flight. Warns once, as the fall stops.
  fn hold_out_of_level(mover: &mut Mover, body: &mut CharacterBody) {
    if body.walk.fall != 0.0 || mover.velocity != Vec3::ZERO {
      // The hole it fell through is a gap in the level's collision, worth finding.
      log::warn!(
        "The actor fell out of the level at {} with no ground it stood on, holding it there",
        body.get_feet()
      );
    }

    body.walk.fall = 0.0;
    mover.velocity = Vec3::ZERO;
  }
}
