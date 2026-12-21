use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectLifecycle, ObjectPlace, TeleportCause};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_camera::MovementCamera;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_step::MovementStep;
use crate::event::mover_event::MoverEvent;
use crate::mode::movement_mode::MovementMode;
use crate::mode::walk_context::WalkContext;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement_config::MovementConfig;
use crate::movement_context::MovementContext;
use crate::mover::Mover;

/// Creatures' movement: each mover row moves as its controller asks, flying or walking in the physics world. The rules
/// keep no state: a step reads the game's `MovementConfig` and writes the mover, the physics world and the registry.
/// Teleports of a creature's record are counted by the registry: a step counts poses, and the game counts new game
/// starts and level entries.
#[derive(Clone, Copy, Debug)]
pub struct Movement;

impl Movement {
  /// Depth in metres below the level's lowest face at which a falling actor has left the level.
  const FALL_OUT_DEPTH: f32 = 10.0;

  /// Faces the context's heading and moves its mover. Flying releases any walking actor; walking creates one when
  /// missing or after a pose, and an actor fallen out of the level is posed standing where it last stood on ground, or
  /// held where it is when it never stood. The creature's record then moves to the feet, as a teleport after any pose,
  /// else as a move. A jump or a landing is then emitted, followed by a completed stride.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses the actor or its move, or when the creature has no record.
  pub fn step(time: &LoopTime, context: MovementContext<'_>) -> XrfResult<()> {
    let MovementContext {
      config,
      id,
      mover,
      input,
      heading,
      capabilities,
      physics,
      ladders,
      objects,
      time_factor,
      events,
      exertion,
    } = context;
    let mut walk_events: Vec<MovementEvent> = Vec::new();

    mover.camera = MovementCamera::facing(mover.camera.position, heading);
    mover.sprint.take_presses(input);

    match mover.mode {
      MovementMode::Fly => {
        if let Some(character) = mover.walk.character.take() {
          physics.remove_character(character)?;
        }

        mover.walk = WalkState::default();
        config.modes.fly.step(&mut mover.camera, input, time.step);
      }
      MovementMode::Walk => {
        // Nothing lies below the level's lowest face to stop a fall, and the physics world has a bounded frame.
        let is_out_of_level: bool = mover.walk.character.is_held()
          && physics
            .get_level_bounds()
            .is_some_and(|bounds| mover.get_feet().y < bounds.min.y - Self::FALL_OUT_DEPTH);

        if is_out_of_level && mover.teleport.is_none() {
          match mover.walk.ground_feet {
            Some(ground_feet) => {
              let eye: f32 = config.modes.walk.get_eye_height(WalkStance::Standing);

              // The hole it fell through is a gap in the level's collision, worth finding.
              log::warn!(
                "The actor fell out of the level at {}, standing it back at {ground_feet}",
                mover.get_feet()
              );
              mover.place(
                MovementCamera::facing(ground_feet + Vec3::Y * eye, heading),
                TeleportCause::Recovery,
              );
            }
            None => {
              Self::hold_out_of_level(mover);

              return Ok(());
            }
          }
        }

        // The walking step reads the camera back from the actor's feet, so a camera stood elsewhere takes the actor
        // with it: taken out here and put back under the camera below, with no stride across the gap.
        if mover.teleport.is_some()
          && let Some(character) = mover.walk.character.take()
        {
          physics.remove_character(character)?;
          mover.walk = WalkState::default();
          mover.strides = WalkStrides::default();
        }

        config.modes.walk.step(
          &mut mover.camera,
          input,
          &mut mover.walk,
          WalkContext {
            sprint: &mut mover.sprint,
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
    }

    let stride: Option<MovementStep> = mover.strides.take(mover.walk.footing.as_ref());
    let teleport: Option<TeleportCause> = mover.teleport.take();
    // Movement follows no graph vertex or level of its own: the creature keeps those the game teleported it to.
    let place: ObjectPlace = objects
      .get_place(id)
      .map(|standing| ObjectPlace {
        position: mover.get_feet(),
        ..standing
      })
      .ok_or_else(|| XrfError::internal(format!("the game holds no record of its mover {id}")))?;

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

  /// Forgets the movers of creatures `lifecycle` released or took offline, their walking actors leaving the physics
  /// world, as X-Ray destroys a character's physics shell as it goes offline.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses to remove an actor, the movers not yet reached kept.
  pub fn forget(
    physics: &mut PhysicsWorld,
    movers: &mut Store<Mover, Online>,
    lifecycle: &ObjectLifecycle,
  ) -> XrfResult<()> {
    for (_, mover) in movers.extract_forgotten(lifecycle) {
      if let Some(character) = mover.walk.character.get() {
        physics.remove_character(character)?;
      }
    }

    Ok(())
  }

  /// Makes again, in `physics`, the walking actor of every mover a load read back holding one unbound, at its feet and
  /// in its stance, so the next step walks on as the saved walk did. Its row is not stamped changed: only the engine's
  /// number changes, which no save or digest holds.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses an actor.
  pub fn rebind(
    physics: &mut PhysicsWorld,
    movers: &mut Store<Mover, Online>,
    config: &MovementConfig,
  ) -> XrfResult<()> {
    for (_, mover) in movers.iter_mut_unstamped() {
      if mover.walk.character.is_unbound() {
        // Where the physics left the feet at its last step, which the camera above them gives back only to a rounding,
        // so the actor steps on from exactly where it was saved.
        let feet: Vec3 = mover
          .walk
          .footing
          .map_or_else(|| mover.get_feet(), |footing| footing.feet);

        config.modes.walk.rebind(&mut mover.walk, physics, feet)?;
      }
    }

    Ok(())
  }

  /// Takes every walking actor of `movers` out of `physics`, as a load does before replacing them, leaving each walk
  /// holding none.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses to remove an actor.
  pub fn release(physics: &mut PhysicsWorld, movers: &mut Store<Mover, Online>) -> XrfResult<()> {
    for (_, mover) in movers.iter_mut_unstamped() {
      if let Some(character) = mover.walk.character.take() {
        physics.remove_character(character)?;
      }
    }

    Ok(())
  }

  /// Stops an actor fallen out of the level with no ground it ever stood on where it is, its record left at the feet
  /// the last step moved it to, as the engine disables a character below the level's floor (`PhOutOfBoundaries`); a
  /// pose or flight moves it on. Warns once, as the fall stops.
  fn hold_out_of_level(mover: &mut Mover) {
    if mover.walk.fall != 0.0 || mover.walk.ground_velocity != Vec3::ZERO {
      // The hole it fell through is a gap in the level's collision, worth finding.
      log::warn!(
        "The actor fell out of the level at {} with no ground it stood on, holding it there",
        mover.get_feet()
      );
    }

    mover.walk.fall = 0.0;
    mover.walk.ground_velocity = Vec3::ZERO;
  }
}
