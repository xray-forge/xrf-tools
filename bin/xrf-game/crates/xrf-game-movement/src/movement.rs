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

/// Creatures' movement: each mover row moves as its controller asks, flying or walking in the physics world by keys, or
/// walking on the level's AI map at a velocity, and falls through the physics world once launched off that map. The
/// rules keep no state: a step reads the game's `MovementConfig` and writes the mover, its body, the physics world and
/// the registry. Teleports of a creature's record are counted by the registry: a step counts poses, and the game counts
/// new game starts and level entries.
#[derive(Clone, Copy, Debug)]
pub struct Movement;

impl Movement {
  /// Depth in metres below the level's lowest face at which a falling creature has left the level.
  const FALL_OUT_DEPTH: f32 = 10.0;

  /// Moves the context's mover by its mode, facing the context's heading, a launch it was given taken first.
  ///
  /// # Errors
  ///
  /// Returns an error when the creature has no record or, moved by keys, no body, and when the physics world refuses
  /// the actor or its move.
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

  /// Turns the eye of the context's creature, which is down, as its controller turns it: all it does until it gets up.
  fn face_fallen(context: MovementContext<'_>) {
    context.mover.launch = None;

    if let Some(body) = context.body {
      body.camera = MovementCamera::facing(body.camera.position, context.heading);
    }
  }

  /// Whether `feet` lie so far below the level's lowest face that nothing is left to stop the fall.
  pub(crate) fn is_out_of_level(physics: &PhysicsWorld, feet: Vec3) -> bool {
    physics
      .get_level_bounds()
      .is_some_and(|bounds| feet.y < bounds.min.y - Self::FALL_OUT_DEPTH)
  }

  /// Walks the context's creature on the AI map at the velocity asked, its record written as a move when it changes.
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

    // What it really moved at, which the floor may have cut short.
    mover.velocity = (walked.position - place.position) / seconds;

    if faced != place {
      objects.move_to(id, faced);
    }

    Ok(())
  }

  /// Faces the context's heading and moves its body by the keys held. Flying releases any walking actor; walking
  /// creates one when missing or after a pose, and an actor fallen out of the level is posed standing where it last
  /// stood on ground, or held where it is when it never stood. The creature's record then moves to the feet, as a
  /// teleport after any pose, else as a move. A jump or a landing is then emitted, followed by a completed stride.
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

      // The walking step reads the camera back from the actor's feet, so a camera stood elsewhere takes the actor
      // with it: taken out here and put back under the camera below, with no stride across the gap.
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
    // A jump would take the creature for one on the floor over its head, so only ground or a pose changes its node.
    let is_placed: bool = teleport.is_some() || body.walk.is_on_ground();
    // Movement follows no graph vertex or level of its own: the creature keeps those the game teleported it to. Off the
    // map it keeps the node it left.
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

  /// Returns where mover `id`'s record stands.
  pub(crate) fn get_place(objects: &ObjectRegistry, id: ObjectId) -> XrfResult<ObjectPlace> {
    objects
      .get_place(id)
      .ok_or_else(|| XrfError::internal(format!("the game holds no record of its mover {id}")))
  }

  /// Forgets the movers and bodies of creatures `lifecycle` released or took offline, their walking actors leaving the
  /// physics world, as X-Ray destroys a character's physics shell as it goes offline, those living in the air or
  /// knocked down standing where they left the ground, and the dead lying as they are.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses to remove an actor, the bodies not yet reached kept.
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

  /// Makes again, in `physics`, the walking actor of every body a load read back holding one unbound, at its feet and
  /// in its stance, so the next step walks on as the saved walk did. Its row is not stamped changed: only the engine's
  /// number changes, which no save or digest holds.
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
        // Where the physics left the feet at its last step, which the camera above them gives back only to a rounding,
        // so the actor steps on from exactly where it was saved.
        let feet: Vec3 = body
          .walk
          .footing
          .map_or_else(|| body.get_feet(), |footing| footing.feet);

        config.modes.walk.rebind(&mut body.walk, physics, feet)?;
      }
    }

    Ok(())
  }

  /// Takes every walking actor of `bodies` out of `physics`, as a load does before replacing them, leaving each walk
  /// holding none.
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

  /// Stops an actor fallen out of the level with no ground it ever stood on where it is, its record left at the feet
  /// the last step moved it to, as the engine disables a character below the level's floor (`PhOutOfBoundaries`); a
  /// pose or flight moves it on. Warns once, as the fall stops.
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
