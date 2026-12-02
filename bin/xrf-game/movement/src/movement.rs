use std::convert::Infallible;

use xrf_error::{XrfError, XrfResult};
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectPlace, StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::event::movement_event::MovementEvent;
use crate::input::movement_input_state::MovementInputState;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::movement_modes::MovementModes;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement_command::MovementCommand;
use crate::movement_context::MovementContext;

/// The player's movement: the camera, which way presentation faces it and what the player holds, the mode they move in
/// and how each mode moves, and what walking keeps between steps (its actor in the physics world, its strides). How
/// many times the camera was stood somewhere rather than moved there is the registry's count of the player's
/// teleports: a step's write of its record counts a pose, and the game counts a new game's start and a level entered
/// as it teleports the record to the level played.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Movement {
  camera: MovementCamera,
  heading: MovementHeading,
  input: MovementInputState,
  mode: MovementMode,
  modes: MovementModes,
  walk: WalkState,
  strides: WalkStrides,
  /// Whether the camera was posed somewhere since the last step, which the walking step takes its actor along to and
  /// the step writes the player's record as a teleport for.
  is_teleported: bool,
}

impl Movement {
  /// Movement in `mode`, each mode moving as `modes` sets, its camera standing at `camera`, facing as it does.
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
    }
  }

  pub fn get_camera(&self) -> &MovementCamera {
    &self.camera
  }

  /// Which way presentation last faced the player.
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

  /// What the walking actor stood on and how it moved at the last step; none in flight.
  pub fn get_footing(&self) -> Option<MovementFooting> {
    self.walk.footing
  }

  /// Where the player's feet stand: below the eye by its height while walking, at the camera in flight.
  pub fn get_feet(&self) -> Vec3 {
    match self.walk.actor {
      Some(_) => self.camera.position - Vec3::Y * self.walk.eye,
      None => self.camera.position,
    }
  }

  /// Moves into another level's physics world, standing at `camera`, facing as it does: what walking kept of the level
  /// left (its actor in that world, its strides) goes with it, and the next walking step puts the actor into the new
  /// world. The player's record is teleported to the level entered by the game, which alone knows that level, as it
  /// is at a new game's start, so the next step moves it on from there rather than counting the teleport again.
  pub fn enter_level(&mut self, camera: MovementCamera) {
    self.camera = camera;
    self.heading = camera.get_heading();
    self.walk = WalkState::default();
    self.strides = WalkStrides::default();
  }

  /// Stands the camera at `camera`, facing as it does: the next step teleports the player there.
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
  type Refusal = Infallible;
  type Context<'a> = MovementContext<'a>;

  fn apply(&mut self, command: MovementCommand) -> LoopOutcome<Infallible> {
    match command {
      MovementCommand::Input(input) => self.input.apply(input.kind),
      MovementCommand::Face(heading) => self.heading = heading,
      MovementCommand::SetCamera(camera) => self.stand(camera),
      MovementCommand::ToggleMode => self.mode = self.mode.toggled(),
    }

    LoopOutcome::Taken
  }

  /// Faces the camera where presentation turned it, then moves it: flying lets go of the actor walking left in the
  /// physics world; walking puts one there where it has none, or where the camera was stood somewhere since the last
  /// step, and tells each stride the feet finish. The player's record then stands where its feet do: teleported there
  /// where the camera was stood somewhere since the last step, however many times, else moved there.
  fn step(
    &mut self,
    time: &LoopTime,
    MovementContext {
      physics,
      objects,
      player,
      events,
    }: MovementContext<'_>,
  ) -> XrfResult<()> {
    self.camera = MovementCamera::facing(self.camera.position, self.heading);

    match self.mode {
      MovementMode::Fly => {
        if let Some(actor) = self.walk.actor.take() {
          physics.remove_actor(actor)?;
        }

        self.walk = WalkState::default();
        self.modes.fly.step(&mut self.camera, &self.input, time.step);
      }
      MovementMode::Walk => {
        // The walking step reads the camera back from the actor's feet, so a camera stood elsewhere takes the actor
        // with it: taken out here and put back under the camera below, with no stride across the gap.
        if self.is_teleported
          && let Some(actor) = self.walk.actor.take()
        {
          physics.remove_actor(actor)?;
          self.walk = WalkState::default();
          self.strides = WalkStrides::default();
        }

        self
          .modes
          .walk
          .step(&mut self.camera, &mut self.input, &mut self.walk, physics, time.step)?;
      }
    }

    if let Some(step) = self.strides.take(self.walk.footing.as_ref()) {
      events.push(MovementEvent::Step(step));
    }

    let is_teleport: bool = std::mem::take(&mut self.is_teleported);
    // Movement follows no graph vertex or level of its own: the player keeps those the game teleported it to.
    let place: ObjectPlace = objects
      .get_place(player)
      .map(|standing| ObjectPlace {
        position: self.get_feet(),
        ..standing
      })
      .ok_or_else(|| XrfError::new_unexpected_error(format!("the game holds no record of its player {player}")))?;

    // todo: write the player's facing into its record, in the spawn's angles, once a save or a system reads it.
    if is_teleport {
      objects.teleport_to(player, place);
    } else {
      objects.move_to(player, place);
    }

    Ok(())
  }
}
