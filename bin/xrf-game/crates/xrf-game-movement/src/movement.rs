use std::convert::Infallible;
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectLifecycle, ObjectPlace, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_step::MovementStep;
use crate::hooks::movement_hooks::MovementHooks;
use crate::input::movement_input_state::MovementInputState;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_context::WalkContext;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement_command::MovementCommand;
use crate::movement_context::MovementContext;

/// Player movement: camera, presented heading, held input, mode settings, and walking state (character controller and
/// strides). Teleports of the player record are counted by the registry: a step counts poses, and the game counts new
/// game starts and level entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Movement {
  camera: MovementCamera,
  heading: MovementHeading,
  input: MovementInputState,
  mode: MovementMode,
  modes: MovementModes,
  walk: WalkState,
  strides: WalkStrides,
  /// Whether the camera was posed since the last step; walking moves its actor there and the step records a teleport.
  is_teleported: bool,
  /// What the game materials do to the walking actor crashing on them.
  materials: Arc<CollisionMaterials>,
}

impl Movement {
  /// Depth in metres below the level's lowest face at which a falling actor has left the level.
  const FALL_OUT_DEPTH: f32 = 10.0;

  /// Creates movement in `mode` with `modes` settings, its camera at `camera`.
  pub fn new(camera: MovementCamera, mode: MovementMode, modes: MovementModes) -> Self {
    Self {
      heading: camera.get_heading(),
      camera,
      input: MovementInputState::default(),
      mode,
      modes,
      walk: WalkState::default(),
      strides: WalkStrides::default(),
      is_teleported: false,
      materials: Arc::default(),
    }
  }

  /// Returns movement whose walking actor crashes on game materials as `materials` says; without, every material
  /// counts as `CollisionMaterial::UNKNOWN`.
  #[must_use]
  pub fn with_materials(self, materials: Arc<CollisionMaterials>) -> Self {
    Self { materials, ..self }
  }

  /// Returns the camera: the walking actor's upright eye, or the flying camera.
  pub fn get_camera(&self) -> &MovementCamera {
    &self.camera
  }

  /// Returns the heading presentation last set.
  pub fn get_heading(&self) -> MovementHeading {
    self.heading
  }

  pub fn get_input(&self) -> &MovementInputState {
    &self.input
  }

  pub fn get_mode(&self) -> MovementMode {
    self.mode
  }

  pub fn get_modes(&self) -> &MovementModes {
    &self.modes
  }

  pub fn get_walk(&self) -> &WalkState {
    &self.walk
  }

  /// Returns the walking actor's footing at the last step; `None` in flight.
  pub fn get_footing(&self) -> Option<MovementFooting> {
    self.walk.footing
  }

  /// Returns the player's feet: below the eye while walking, at the camera in flight.
  pub fn get_feet(&self) -> Vec3 {
    match self.walk.character {
      Some(_) => self.camera.position - Vec3::Y * self.walk.eye,
      None => self.camera.position,
    }
  }

  /// Moves into another level's physics world standing at `feet`, facing `heading`, the camera at the standing eye
  /// height over them in either mode. Walking state of the old level is dropped, and the next walking step creates the
  /// actor in the new world. The game teleports the player record to the entered level, so the next step moves it on
  /// instead of counting another teleport.
  pub fn enter_level(&mut self, feet: Vec3, heading: MovementHeading) {
    let eye: f32 = self.modes.walk.get_eye_height(WalkStance::Standing);

    self.camera = MovementCamera::facing(feet + Vec3::Y * eye, heading);
    self.heading = heading;
    self.walk = WalkState::default();
    self.strides = WalkStrides::default();
  }

  /// Stops an actor fallen out of the level with no ground it ever stood on where it is, its record left at the feet
  /// the last step moved it to, as monolith disables a character below the level's floor (`PhOutOfBoundaries`); a
  /// pose or flight moves it on. Warns once, as the fall stops.
  fn hold_out_of_level(&mut self) {
    if self.walk.fall != 0.0 || self.walk.ground_velocity != Vec3::ZERO {
      // The hole it fell through is a gap in the level's collision, worth finding.
      log::warn!(
        "The actor fell out of the level at {} with no ground it stood on, holding it there",
        self.get_feet()
      );
    }

    self.walk.fall = 0.0;
    self.walk.ground_velocity = Vec3::ZERO;
  }

  /// Places the camera at `camera`; the next step teleports the player there.
  fn stand(&mut self, camera: MovementCamera) {
    self.camera = camera;
    self.heading = camera.get_heading();
    self.is_teleported = true;
  }
}

impl StateDigest for Movement {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      camera,
      heading,
      input,
      mode,
      modes,
      walk,
      strides,
      is_teleported,
      // Read from the tree at the game's start; no step writes it.
      materials: _,
    } = self;

    camera.digest(hasher);
    heading.digest(hasher);
    input.digest(hasher);
    mode.digest(hasher);
    modes.digest(hasher);
    walk.digest(hasher);
    strides.digest(hasher);
    is_teleported.digest(hasher);
  }
}

impl LoopSystem for Movement {
  type Command = MovementCommand;
  /// Every movement command is taken.
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = MovementContext<'a>;
  type Deferred = ObjectLifecycle;

  fn apply(&mut self, command: MovementCommand, (): ()) -> LoopOutcome<Infallible> {
    match command {
      MovementCommand::Input(input) => self.input.apply(input.kind),
      MovementCommand::Face(heading) => self.heading = heading,
      MovementCommand::SetCamera(camera) => self.stand(camera),
      MovementCommand::ToggleMode => self.mode = self.mode.toggled(),
    }

    LoopOutcome::Taken
  }

  /// Applies the presented heading, turned by the context's look, and moves. Flying releases any walking actor; walking creates one when missing or
  /// after a pose, and an actor fallen out of the level is posed standing where it last stood on ground, or held
  /// where it is when it never stood. The player
  /// record then moves to the feet, as a teleport after any pose, else as a move. A jump or a landing is then told to
  /// its hook and emitted, followed by a completed stride.
  fn step(
    &mut self,
    time: &LoopTime,
    MovementContext {
      physics,
      ladders,
      objects,
      player,
      look,
      stamina,
      time_factor,
      hooks,
      events,
    }: MovementContext<'_>,
  ) -> XrfResult<()> {
    let mut walk_events: Vec<MovementEvent> = Vec::new();
    let facing: MovementHeading = self.heading.turned(look.yaw, look.pitch);

    self.camera = MovementCamera::facing(self.camera.position, facing);

    match self.mode {
      MovementMode::Fly => {
        if let Some(character) = self.walk.character.take() {
          physics.remove_character(character)?;
        }

        self.walk = WalkState::default();
        self.modes.fly.step(&mut self.camera, &self.input, time.step);
      }
      MovementMode::Walk => {
        // Nothing lies below the level's lowest face to stop a fall, and the physics world has a bounded frame.
        let is_out_of_level: bool = self.walk.character.is_some()
          && physics
            .get_level_bounds()
            .is_some_and(|(lowest, _)| self.get_feet().y < lowest.y - Self::FALL_OUT_DEPTH);

        if is_out_of_level && !self.is_teleported {
          match self.walk.ground_feet {
            Some(ground_feet) => {
              let eye: f32 = self.modes.walk.get_eye_height(WalkStance::Standing);

              // The hole it fell through is a gap in the level's collision, worth finding.
              log::warn!(
                "The actor fell out of the level at {}, standing it back at {ground_feet}",
                self.get_feet()
              );
              self.stand(MovementCamera::facing(ground_feet + Vec3::Y * eye, facing));
            }
            None => {
              self.hold_out_of_level();

              return Ok(());
            }
          }
        }

        // The walking step reads the camera back from the actor's feet, so a camera stood elsewhere takes the actor
        // with it: taken out here and put back under the camera below, with no stride across the gap.
        if self.is_teleported
          && let Some(character) = self.walk.character.take()
        {
          physics.remove_character(character)?;
          self.walk = WalkState::default();
          self.strides = WalkStrides::default();
        }

        self.modes.walk.step(
          &mut self.camera,
          &mut self.input,
          &mut self.walk,
          WalkContext {
            physics,
            ladders,
            stamina,
            step: time.step,
            time_factor,
            materials: &self.materials,
            events: &mut walk_events,
          },
        )?;
      }
    }

    let stride: Option<MovementStep> = self.strides.take(self.walk.footing.as_ref());
    let is_teleport: bool = std::mem::take(&mut self.is_teleported);
    // Movement follows no graph vertex or level of its own: the player keeps those the game teleported it to.
    let place: ObjectPlace = objects
      .get_place(player)
      .map(|standing| ObjectPlace {
        position: self.get_feet(),
        ..standing
      })
      .ok_or_else(|| XrfError::new_internal_error(format!("the game holds no record of its player {player}")))?;

    // todo: write the player's facing into its record, in the spawn's angles, once a save or a system reads it.
    if is_teleport {
      objects.teleport_to(player, place);
    } else {
      objects.move_to(player, place);
    }

    for event in &walk_events {
      match event {
        MovementEvent::Jump(jump) => hooks.get(&MovementHooks::ON_JUMP)?(objects, jump),
        MovementEvent::Landing(landing) => hooks.get(&MovementHooks::ON_LAND)?(objects, landing),
        MovementEvent::Step(_) => {}
      }
    }

    events.extend(walk_events);
    events.extend(stride.map(MovementEvent::Step));

    Ok(())
  }

  /// Keeps nothing by object id but the player, whom the registry never releases while the game runs.
  fn apply_deferred(&mut self, _: &ObjectLifecycle) {}
}
