use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;
use xrf_physics::{
  CharacterControllerId, CharacterControllerSettings, CharacterControllerState, GroundState, PhysicsWorld,
};

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::input::movement_action::MovementAction;
use crate::input::movement_input_state::MovementInputState;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::walk_pace::WalkPace;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;

/// On-foot movement like X-Ray's actor: move along the ground facing the view, running unless accel walks; a toggled
/// sprint runs faster; up jumps; down crouches, low with accel. The control acceleration is `walk_accel` times the pace
/// factors (`g_cl_CheckControls`), and speed is capped at a tenth of it (`SetMaximumVelocity`). Defaults are Anomaly's
/// `[actor]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkMode {
  /// Walking control acceleration in m/s² (`walk_accel`).
  pub walk_accel: f32,
  /// Running factor (`run_coef`); `run_back` is `run_back_coef`.
  pub run: f32,
  pub run_back: f32,
  /// Walking backwards factor (`walk_back_coef`).
  pub walk_back: f32,
  /// Sprint factor over running (`sprint_koef`).
  pub sprint: f32,
  /// Crouch factor (`crouch_coef`).
  pub crouch: f32,
  /// Standing strafe factor walking (`walk_strafe_coef`); `run_strafe` is `run_strafe_coef`. 1 when unset, as in Call
  /// of Pripyat and Anomaly.
  pub walk_strafe: f32,
  pub run_strafe: f32,
  /// Share of acceleration that steers in the air (`air_control_param`).
  pub air_control: f32,
  /// Initial jump speed upwards in m/s (`jump_speed`).
  pub jump_speed: f32,
  /// Crouched height in metres (`ph_box1`).
  pub crouch_height: f32,
  /// Low crouch height in metres (`ph_box2`).
  pub low_height: f32,
  /// Eye height as a share of the box height minus X-Ray's 5 cm (`camera_height_factor`, `ActorCameras.cpp`).
  pub eye_factor: f32,
  /// Eye speed in m/s when moving to a new stance height.
  pub eye_speed: f32,
  pub character: CharacterControllerSettings,
}

impl Default for WalkMode {
  fn default() -> Self {
    Self {
      walk_accel: 11.5,
      run: 2.41,
      run_back: 1.33,
      walk_back: 0.61,
      sprint: 2.08,
      crouch: 0.45,
      walk_strafe: 1.0,
      run_strafe: 1.0,
      air_control: 0.02,
      jump_speed: 6.85,
      crouch_height: 1.34,
      low_height: 0.44,
      eye_factor: 0.92,
      // Ours: X-Ray's camera follows the box's height through its own effectors.
      eye_speed: 3.0,
      character: CharacterControllerSettings::default(),
    }
  }
}

impl StateDigest for WalkMode {
  /// Digests its values, then the actor shape, which the physics crate cannot digest.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      walk_accel,
      run,
      run_back,
      walk_back,
      sprint,
      crouch,
      walk_strafe,
      run_strafe,
      air_control,
      jump_speed,
      crouch_height,
      low_height,
      eye_factor,
      eye_speed,
      character:
        CharacterControllerSettings {
          height,
          radius,
          mass,
          max_slope_degrees,
          step_up,
        },
    } = self;

    walk_accel.digest(hasher);
    run.digest(hasher);
    run_back.digest(hasher);
    walk_back.digest(hasher);
    sprint.digest(hasher);
    crouch.digest(hasher);
    walk_strafe.digest(hasher);
    run_strafe.digest(hasher);
    air_control.digest(hasher);
    jump_speed.digest(hasher);
    crouch_height.digest(hasher);
    low_height.digest(hasher);
    eye_factor.digest(hasher);
    eye_speed.digest(hasher);
    height.digest(hasher);
    radius.digest(hasher);
    mass.digest(hasher);
    max_slope_degrees.digest(hasher);
    step_up.digest(hasher);
  }
}

impl WalkMode {
  /// X-Ray's speed cap as a share of control acceleration.
  const SPEED_PER_ACCELERATION: f32 = 0.1;

  /// Returns the ground speed in m/s at `factor` times `walk_accel`: walking at 1, running at `run`.
  pub fn get_speed(&self, factor: f32) -> f32 {
    self.walk_accel * factor * Self::SPEED_PER_ACCELERATION
  }

  /// Height X-Ray subtracts from the box before placing the eye (`cammera_into_collision_shift`).
  const EYE_SHIFT: f32 = 0.05;

  /// Returns the eye height over the feet in `stance`.
  pub fn get_eye_height(&self, stance: WalkStance) -> f32 {
    self.eye_factor * (self.get_height(stance) - Self::EYE_SHIFT)
  }

  /// Returns the actor height in `stance`.
  pub fn get_height(&self, stance: WalkStance) -> f32 {
    match stance {
      WalkStance::Standing => self.character.height,
      WalkStance::Crouching => self.crouch_height,
      WalkStance::CrouchingLow => self.low_height,
    }
  }

  /// Moves the actor in `physics` along `camera`'s heading by the held input for `step`, creating it at the camera's
  /// feet when `state` has none. The camera ends at the actor's eye with its heading kept.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses the actor or its move.
  pub(crate) fn step(
    &self,
    camera: &mut MovementCamera,
    input: &mut MovementInputState,
    state: &mut WalkState,
    physics: &mut PhysicsWorld,
    step: Duration,
  ) -> XrfResult {
    let heading: MovementHeading = camera.get_heading();
    let character: CharacterControllerId = match state.character {
      Some(character) => character,
      None => {
        let eye: f32 = self.get_eye_height(WalkStance::Standing);
        let character: CharacterControllerId =
          physics.create_character(&self.character, camera.position - Vec3::Y * eye)?;

        *state = WalkState {
          character: Some(character),
          eye,
          ..WalkState::default()
        };

        character
      }
    };
    let seconds: f32 = step.as_secs_f32();
    let before: CharacterControllerState = physics.get_character(character)?;

    self.change_stance(input, state, physics, character, before.ground)?;

    let acceleration: f32 = self.get_acceleration(input, state.stance);
    // Along the ground, whatever the pitch: yaw turns `+z` towards `+x`, so the right of a heading is its forward
    // turned a quarter further.
    let (sin, cos): (f32, f32) = heading.yaw.sin_cos();
    let forward: Vec3 = Vec3::new(sin, 0.0, cos);
    let right: Vec3 = Vec3::new(cos, 0.0, -sin);
    let direction: Vec3 = (forward * input.get_axis(MovementAction::Forward, MovementAction::Back)
      + right * input.get_axis(MovementAction::Right, MovementAction::Left))
    .normalize_or_zero();
    let wanted: Vec3 = direction * acceleration * Self::SPEED_PER_ACCELERATION;
    // The ground speeds the actor up and slows it down at its acceleration; the air barely steers it.
    let grip: f32 = match before.ground {
      GroundState::OnGround => 1.0,
      GroundState::OnSteepGround | GroundState::InAir => self.air_control,
    };
    let change: Vec3 = wanted - state.ground_velocity;
    // Stopping slows at least as hard as a run speeds up.
    let most: f32 = acceleration.max(self.walk_accel * self.run) * grip * seconds;

    state.ground_velocity += change.clamp_length_max(most);
    // A jump leaves the ground rising, which the engine may still count as standing for a tick: standing resets the
    // fall only while it is not rising. A crouched actor does not jump.
    state.fall = match before.ground {
      GroundState::OnGround if state.fall <= 0.0 => {
        if input.is_held(MovementAction::Up) && state.stance == WalkStance::Standing {
          self.jump_speed
        } else {
          0.0
        }
      }
      _ => state.fall + PhysicsWorld::GRAVITY.y * seconds,
    };

    let after: CharacterControllerState =
      physics.move_character(character, state.ground_velocity + Vec3::Y * state.fall, seconds)?;
    // Falling is never faster than the feet went down: ground that holds the actor, however steep it reads, keeps
    // gravity from building speed the actor cannot use, while a slide keeps the speed it slid at.
    if state.fall < 0.0 {
      state.fall = state.fall.max(((after.feet.y - before.feet.y) / seconds).min(0.0));
    }

    let eye: f32 = self.get_eye_height(state.stance);

    state.eye += (eye - state.eye).clamp(-self.eye_speed * seconds, self.eye_speed * seconds);
    state.footing = Some(MovementFooting {
      feet: after.feet,
      ground_material: after.ground_material,
      pace: self.get_pace(input, state.stance),
      speed: state.ground_velocity.length(),
    });
    *camera = MovementCamera::facing(after.feet + Vec3::Y * state.eye, heading);

    Ok(())
  }

  /// Changes stance as X-Ray's actor does: down crouches only on the ground, low with accel held; any change happens
  /// only when the new box fits.
  fn change_stance(
    &self,
    input: &MovementInputState,
    state: &mut WalkState,
    physics: &mut PhysicsWorld,
    character: CharacterControllerId,
    ground: GroundState,
  ) -> XrfResult {
    let wanted: WalkStance = if !input.is_held(MovementAction::Down) {
      WalkStance::Standing
    } else if input.is_held(MovementAction::Accel) {
      WalkStance::CrouchingLow
    } else {
      WalkStance::Crouching
    };
    let is_allowed: bool = wanted == WalkStance::Standing || ground == GroundState::OnGround;

    if wanted != state.stance && is_allowed && physics.reshape_character(character, self.get_height(wanted))? {
      state.stance = wanted;
    }

    Ok(())
  }

  /// Returns the control acceleration for the held input, scaling `walk_accel` as `g_cl_CheckControls` does: running
  /// unless accel, back factors backwards, crouch, standing strafe and sprint factors. Sprint stays on while running
  /// forward or sideways standing and drops otherwise; sideways alone adds nothing until forward is held again.
  fn get_acceleration(&self, input: &mut MovementInputState, stance: WalkStance) -> f32 {
    let forward: f32 = input.get_axis(MovementAction::Forward, MovementAction::Back);
    let side: f32 = input.get_axis(MovementAction::Right, MovementAction::Left);
    let is_crouched: bool = stance != WalkStance::Standing;
    let is_running: bool = !input.is_held(MovementAction::Accel);

    if !(forward > 0.0 || side != 0.0) || is_crouched || !is_running {
      input.stop_sprinting();
    }

    let is_backwards: bool = forward < 0.0;
    let pace: f32 = if is_running && is_backwards {
      self.run_back
    } else if is_running {
      self.run
    } else if is_backwards {
      self.walk_back
    } else {
      1.0
    };
    let crouch: f32 = if is_crouched { self.crouch } else { 1.0 };
    let sprint: f32 = if Self::is_sprinting(input) { self.sprint } else { 1.0 };
    let strafe: f32 = if side == 0.0 || is_crouched {
      1.0
    } else if is_running {
      self.run_strafe
    } else {
      self.walk_strafe
    };

    self.walk_accel * pace * crouch * sprint * strafe
  }

  /// Returns whether the sprint factor applies: toggled on and moving forward or back, as X-Ray clears it on
  /// sideways-only frames.
  fn is_sprinting(input: &MovementInputState) -> bool {
    input.is_sprinting() && input.get_axis(MovementAction::Forward, MovementAction::Back) != 0.0
  }

  fn get_pace(&self, input: &MovementInputState, stance: WalkStance) -> WalkPace {
    if stance != WalkStance::Standing {
      WalkPace::Crouch
    } else if Self::is_sprinting(input) {
      WalkPace::Sprint
    } else if input.is_held(MovementAction::Accel) {
      WalkPace::Walk
    } else {
      WalkPace::Run
    }
  }
}
