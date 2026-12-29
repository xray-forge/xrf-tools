use std::f32::consts::FRAC_PI_4;

use serde::Serialize;
use xrf_error::XrfResult;
use xrf_game_contract::{MovementAction, MovementCapabilities, MovementHeading, MovementInputState, StaminaActivity};
use xrf_game_serialization::StateHandle;
use xrf_math::glam::Vec3;
use xrf_physics::{
  CharacterControllerId, CharacterControllerSettings, CharacterControllerState, GroundState, PhysicsWorld,
};

use crate::camera::movement_camera::MovementCamera;
use crate::collision::collision_material::CollisionMaterial;
use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_crash::MovementCrash;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_jump::MovementJump;
use crate::event::movement_landing::MovementLanding;
use crate::input::movement_sprint::MovementSprint;
use crate::ladder::ladder_climber::LadderClimber;
use crate::ladder::movement_ladder::MovementLadder;
use crate::ladder::walk_ladder::WalkLadder;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::walk_context::WalkContext;
use crate::mode::walk_lean::WalkLean;
use crate::mode::walk_pace::WalkPace;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;

/// Movement on foot like X-Ray's actor, with settings from `[actor]`.
///
/// The move keys run along the ground, and accelerate walks instead. A toggled sprint runs faster, up jumps, down
/// crouches, low with accelerate held, and a lean key leans. Walking into a ladder while looking at it climbs it.
///
/// The control acceleration is `walk_accel` times the pace factors (`g_cl_CheckControls`), and speed is capped at a
/// tenth of it (`SetMaximumVelocity`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct WalkMode {
  /// Walking control acceleration in m/s² (`walk_accel`).
  pub walk_accel: f32,
  /// Running factor (`run_coef`).
  pub run: f32,
  /// Running backwards factor (`run_back_coef`).
  pub run_back: f32,
  /// Walking backwards factor (`walk_back_coef`).
  pub walk_back: f32,
  /// Sprint factor over running (`sprint_koef`).
  pub sprint: f32,
  /// Crouch factor (`crouch_coef`).
  pub crouch: f32,
  /// Ladder climbing factor (`climb_coef`).
  pub climb: f32,
  /// Walking factor of any move with a sideways key held, never applied crouched (`walk_strafe_coef`).
  ///
  /// The three strafe factors are 1 when unset, as Call of Pripyat leaves them.
  pub walk_strafe: f32,
  /// Running strafe factor (`run_strafe_coef`).
  pub run_strafe: f32,
  /// Sprinting strafe factor (`sprint_strafe_coef`).
  pub sprint_strafe: f32,
  /// Share of the acceleration that steers in the air (`air_control_param`).
  pub air_control: f32,
  /// Initial jump speed upwards in m/s (`jump_speed`).
  pub jump_speed: f32,
  /// Crouched height in metres (`ph_box1_size`).
  pub crouch_height: f32,
  /// Low crouch height in metres (`ph_box2_size`).
  pub low_height: f32,
  /// Eye height as a share of the box height minus X-Ray's 5 cm (`camera_height_factor`, `ActorCameras.cpp`).
  pub eye_factor: f32,
  /// Speed in m/s of the eye moving to a new stance height.
  pub eye_speed: f32,
  /// Torso roll of a full lean in radians: X-Ray's 45° (`ACTOR_LLOOKOUT_ANGLE`) times its scripts' lookout factor, 1
  /// unless a script sets it.
  pub lean_angle: f32,
  /// Contact speed in m/s from which a landing hurts (`ph_crash_speed_min`).
  pub crash_speed_min: f32,
  /// Contact speed in m/s at which a landing takes all health (`ph_crash_speed_max`).
  pub crash_speed_max: f32,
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
      climb: 0.5,
      walk_strafe: 1.0,
      run_strafe: 1.0,
      sprint_strafe: 1.0,
      air_control: 0.02,
      jump_speed: 6.85,
      crouch_height: 1.34,
      low_height: 0.44,
      eye_factor: 0.92,
      // Not an X-Ray setting: there the camera follows the box's height through effectors.
      eye_speed: 3.0,
      lean_angle: FRAC_PI_4,
      crash_speed_min: 15.0,
      crash_speed_max: 41.0,
      character: CharacterControllerSettings::default(),
    }
  }
}

impl WalkMode {
  /// Speed cap as a share of the control acceleration, from X-Ray.
  const SPEED_PER_ACCELERATION: f32 = 0.1;

  /// Highest speed of the actor in m/s, falling included (`default_l_limit`, applied by
  /// `CPHSimpleCharacter::SetVelocity`).
  pub(crate) const SPEED_LIMIT: f32 = 150.0;

  /// Metres above and below the feet within which ground straight under them counts as stood on.
  const GROUND_PROBE: f32 = 0.1;

  /// Metres X-Ray subtracts from the box height before placing the eye (`cammera_into_collision_shift`).
  const EYE_SHIFT: f32 = 0.05;

  /// Share of a sideways key counted in a sprint (`g_cl_CheckControls`).
  const SPRINT_SIDEWAYS: f32 = 0.5;

  /// Speed in m/s below which a moving actor counts as standing (`g_cl_ValidateMState`).
  const STANDING_SPEED: f32 = 0.2;

  /// Returns the ground speed in m/s at `factor` times `walk_accel`: walking at 1, running at `run`.
  pub fn get_speed(&self, factor: f32) -> f32 {
    self.walk_accel * factor * Self::SPEED_PER_ACCELERATION
  }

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

  /// Moves the actor along `camera`'s heading by the held input for the step, creating it under the camera when `state`
  /// has none.
  ///
  /// The capabilities refuse a sprint, a run, a jump or any move, as the engine's stamina does, and a lean refuses a
  /// run. A ladder the actor touches is climbed as in `CElevatorState`: along its run at the climbing factor, standing,
  /// without gravity, running or jumping.
  ///
  /// The camera ends at the actor's upright eye with its heading kept. The lean bends only the drawn view
  /// (`MovementCamera::leaned`), as far as `WalkLean` allows. Jumps and landings go to the context's events, and the
  /// activity to its exertion.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses the actor or its move.
  pub(crate) fn step(
    &self,
    camera: &mut MovementCamera,
    input: &MovementInputState,
    state: &mut WalkState,
    WalkContext {
      velocity: ground_velocity,
      sprint,
      physics,
      ladders,
      objects,
      capabilities,
      step,
      time_factor,
      materials,
      events,
      exertion,
    }: WalkContext<'_>,
  ) -> XrfResult {
    let heading: MovementHeading = camera.get_heading();
    let character: CharacterControllerId = match state.character.get() {
      Some(character) => character,
      None => {
        let eye: f32 = self.get_eye_height(WalkStance::Standing);
        let feet: Vec3 = camera.position - Vec3::Y * eye;
        let character: CharacterControllerId = physics.create_character(&self.character, feet)?;

        *state = WalkState {
          character: StateHandle::Bound(character),
          eye,
          ..WalkState::default()
        };
        *ground_velocity = Vec3::ZERO;

        character
      }
    };
    let seconds: f32 = step.as_secs_f32();
    let before: CharacterControllerState = physics.get_character(character)?;

    self.change_stance(input, state, physics, character, before.ground)?;
    state.set_lean(input.get_lean());

    Self::end_sprint(input, state, sprint);

    let acceleration: f32 = self.get_acceleration(input, state, *sprint, capabilities);
    // Directions lie along the ground at any pitch. Yaw turns `+z` toward `+x`, so right is forward turned a quarter
    // further.
    let (sin, cos): (f32, f32) = heading.yaw.sin_cos();
    let forward: Vec3 = Vec3::new(sin, 0.0, cos);
    let right: Vec3 = Vec3::new(cos, 0.0, -sin);
    // A sprint counts a sideways key half, so a sprinting diagonal leans forward (`g_cl_CheckControls`).
    let sideways: f32 = if Self::is_sprinting(*sprint, state, capabilities) {
      Self::SPRINT_SIDEWAYS
    } else {
      1.0
    };
    // The move keys do nothing for an actor that may not walk, such as an exhausted one (`CanMove`).
    let can_move: bool = capabilities.can_walk;
    let keyed: Vec3 = if can_move {
      (forward * input.get_axis(MovementAction::Forward, MovementAction::Back)
        + right * input.get_axis(MovementAction::Right, MovementAction::Left) * sideways)
        .normalize_or_zero()
    } else {
      Vec3::ZERO
    };
    let climber: LadderClimber = LadderClimber {
      foot: before.feet + Vec3::Y * self.character.radius,
      radius: self.character.radius,
      height: self.character.height,
      look: camera.get_forward(),
      control: keyed * acceleration,
    };

    state.control = climber.control.length();
    state.ladder = WalkLadder::find(state.ladder.take(), ladders, objects, &climber).and_then(|held| {
      let ladder: &MovementLadder = held.find_ladder(ladders)?;

      held.update(ladder, &climber, seconds)
    });

    let climbing: Option<Vec3> = state
      .ladder
      .as_ref()
      .and_then(|held| held.get_control_direction(held.find_ladder(ladders)?, &climber));
    // Near a ladder's end the keys walk the actor toward it along the ground. While climbing they move it along the
    // run.
    let direction: Vec3 = match climbing {
      Some(towards) if !state.is_climbing() => Vec3::new(towards.x, 0.0, towards.z).normalize_or_zero(),
      _ => keyed,
    };
    let wanted: Vec3 = direction * acceleration * Self::SPEED_PER_ACCELERATION;
    // An actor leaving the ground may still count as standing for a tick.
    let is_in_air: bool = before.ground == GroundState::InAir || state.fall > 0.0;
    // The ground gives the full acceleration, and the air barely steers.
    let grip: f32 = match before.ground {
      GroundState::OnGround if !is_in_air => 1.0,
      _ => self.air_control,
    };
    // The air takes no speed while no key is held (`CPHSimpleCharacter::ApplyAcceleration`).
    let change: Vec3 = if is_in_air && direction == Vec3::ZERO {
      Vec3::ZERO
    } else {
      wanted - *ground_velocity
    };
    // Stopping slows at least as hard as a run speeds up.
    let most: f32 = acceleration.max(self.walk_accel * self.run) * grip * seconds;

    *ground_velocity += change.clamp_length_max(most);

    // Climbing goes as fast as the keys push, along the ladder: no gravity, no inertia (`clbClimbingUp`).
    // todo: hold the view's yaw within reach of the ladder's front while climbing, as `cam_SetLadder` clamps it.
    let climb: Option<Vec3> = state
      .is_climbing()
      .then(|| climbing.unwrap_or(Vec3::ZERO) * climber.control.length() * Self::SPEED_PER_ACCELERATION);

    if let Some(climb) = climb {
      *ground_velocity = Vec3::new(climb.x, 0.0, climb.z);
    }

    let is_jump_held: bool = input.is_held(MovementAction::Up);

    if !is_jump_held {
      state.is_jump_latched = false;
    }

    state.landing = (state.landing - seconds).max(0.0);
    // A jump leaves the ground rising, which the engine may still count as standing for a tick: standing resets the
    // fall only while it is not rising.
    // todo: jump off a ladder away from it, as `GetJumpDir` aims a climbing actor's jump.
    state.fall = match before.ground {
      _ if let Some(climb) = climb => climb.y,
      GroundState::OnGround if state.fall <= 0.0 => {
        state.jump_wait = (state.jump_wait - seconds).max(0.0);

        if is_jump_held && can_move && capabilities.can_jump && Self::can_jump(state) {
          state.is_jump_latched = true;
          state.jump_wait = WalkState::JUMP_WAIT;
          exertion.jumped = true;
          events.push(MovementEvent::Jump(MovementJump {
            feet: before.feet,
            material: before.get_contact_material(),
          }));

          self.jump_speed
        } else {
          0.0
        }
      }
      _ => state.fall + PhysicsWorld::GRAVITY.y * seconds,
    };

    // Speed before the ground stops the fall.
    let impact: f32 = (-state.fall).max(0.0);
    // A long fall stops gaining speed at the limit. The fall then keeps the speed the feet went down at.
    let pushed: Vec3 = (*ground_velocity + Vec3::Y * state.fall).clamp_length_max(Self::SPEED_LIMIT);
    // The held ladder blocks as its shell does in X-Ray, because the level's collision has none.
    let velocity: Vec3 = match state.ladder.as_ref().and_then(|held| held.find_ladder(ladders)) {
      Some(ladder) => ladder.block(&climber, pushed, seconds),
      None => pushed,
    };

    *ground_velocity = Vec3::new(velocity.x, 0.0, velocity.z);

    let after: CharacterControllerState = physics.move_character(character, velocity, seconds)?;
    // The fall is never faster than the feet went down. Ground that holds the actor, even if it reads as steep, builds
    // up no speed, while a slide keeps its speed.
    if state.fall < 0.0 {
      state.fall = state.fall.max(((after.feet.y - before.feet.y) / seconds).min(0.0));
    }

    // Only ground straight under the feet counts, as an actor placed back where the capsule touches only at its edge
    // would fall.
    if after.ground == GroundState::OnGround
      && physics
        .find_ground(after.feet + Vec3::Y * Self::GROUND_PROBE, 2.0 * Self::GROUND_PROBE)?
        .is_some()
    {
      state.ground_feet = Some(after.feet);
    }

    // A ladder holds the actor up as ground does (`peAtWall`), so it has no fall speed.
    if climb.is_some() {
      state.fall = 0.0;
      state.air_time = 0.0;
      state.is_falling = false;
    } else if let Some(landing) = state.track_air(&after, impact, seconds) {
      let slide: f32 = ground_velocity.length();

      events.push(MovementEvent::Landing(MovementLanding {
        crash: self.get_crash(
          impact,
          slide,
          [after.ground_material, after.passable_material].into_iter().flatten(),
          materials,
        ),
        ..landing
      }));
    }

    let eye: f32 = self.get_eye_height(state.stance);
    let pace: WalkPace = Self::get_pace(input, state, *sprint, capabilities);
    let speed: f32 = climb.map_or(ground_velocity.length(), Vec3::length);

    exertion.activity = Self::get_activity(pace, direction, speed);
    exertion.game_seconds = seconds * time_factor;
    state.eye += (eye - state.eye).clamp(-self.eye_speed * seconds, self.eye_speed * seconds);
    state.footing = Some(MovementFooting {
      feet: after.feet,
      ground_material: after.ground_material,
      passable_material: after.passable_material,
      pace,
      speed,
    });
    *camera = MovementCamera::facing(after.feet + Vec3::Y * state.eye, heading);

    // Limited last, from the eye's new place, so walking up to a wall shortens the lean in the same step.
    let lean: WalkLean = WalkLean {
      camera: *camera,
      eye: state.eye,
      angle: self.lean_angle,
    };

    state.ease_lean(seconds, |side| lean.find_limit(side, physics))
  }

  /// Returns the crash of a landing at `fall` m/s down and `slide` m/s along the ground on the materials `met`
  /// (`UpdateStaticDamage`, `UpdateCollisionDamage`).
  ///
  /// The material with the highest contact speed decides, and only a speed over the least crash speed hurts. The engine
  /// counts every contact in a step, but only a landing comes near that speed.
  pub(crate) fn get_crash(
    &self,
    fall: f32,
    slide: f32,
    met: impl IntoIterator<Item = u16>,
    materials: &CollisionMaterials,
  ) -> Option<MovementCrash> {
    let (speed, material): (f32, CollisionMaterial) = met
      .into_iter()
      .map(|id| materials.get(id))
      .map(|material| (material.get_contact_speed(fall, slide), material))
      .max_by(|a, b| a.0.total_cmp(&b.0))?;

    (speed > self.crash_speed_min).then_some(MovementCrash {
      power: (speed - self.crash_speed_min) / (self.crash_speed_max - self.crash_speed_min),
      speed,
      is_injurious: material.is_injurious,
    })
  }

  /// Returns whether a standing actor may jump (`CActor::CanJump`): upright, with the jump key released since the last
  /// jump or landing and the wait after it over.
  fn can_jump(state: &WalkState) -> bool {
    state.stance == WalkStance::Standing && !state.is_jump_latched && state.jump_wait <= 0.0
  }

  /// Creates the actor of `state` again after a load, at `feet` in its saved stance. The other fields stay as saved.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses the actor or its shape.
  pub(crate) fn rebind(&self, state: &mut WalkState, physics: &mut PhysicsWorld, feet: Vec3) -> XrfResult {
    let character: CharacterControllerId = physics.create_character(&self.character, feet)?;

    // A crouch shrinks the standing shape, so it always fits.
    if state.stance != WalkStance::Standing {
      physics.reshape_character(character, self.get_height(state.stance))?;
    }

    state.character = StateHandle::Bound(character);

    Ok(())
  }

  /// Changes the stance by the held input when the new box fits. Crouching starts only on the ground, low with
  /// accelerate held.
  fn change_stance(
    &self,
    input: &MovementInputState,
    state: &mut WalkState,
    physics: &mut PhysicsWorld,
    character: CharacterControllerId,
    ground: GroundState,
  ) -> XrfResult {
    // A ladder keeps the actor standing (`mcClimb`).
    let wanted: WalkStance = if !input.is_held(MovementAction::Down) || state.is_climbing() {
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

  /// Ends `sprint` unless the actor runs forward, standing and off a ladder (`g_cl_CheckControls`).
  ///
  /// A released crouch that waits for room to stand keeps it too. Only the keys count: a refused run or sprint keeps
  /// the toggle until the body may sprint again.
  fn end_sprint(input: &MovementInputState, state: &WalkState, sprint: &mut MovementSprint) {
    let is_crouched: bool = state.stance != WalkStance::Standing;
    let is_standing_up: bool = is_crouched && !input.is_held(MovementAction::Down);
    let is_sprint_kept: bool = input.get_axis(MovementAction::Forward, MovementAction::Back) > 0.0
      && !input.is_held(MovementAction::Accel)
      && !is_crouched
      && !state.is_climbing();

    if !is_sprint_kept && !is_standing_up {
      sprint.stop();
    }
  }

  /// Returns the control acceleration for the held input: `walk_accel` times the run, back, crouch, climb, strafe and
  /// sprint factors that apply (`g_cl_CheckControls`).
  fn get_acceleration(
    &self,
    input: &MovementInputState,
    state: &WalkState,
    toggle: MovementSprint,
    capabilities: MovementCapabilities,
  ) -> f32 {
    let forward: f32 = input.get_axis(MovementAction::Forward, MovementAction::Back);
    let side: f32 = input.get_axis(MovementAction::Right, MovementAction::Left);
    let is_crouched: bool = state.stance != WalkStance::Standing;
    let is_running: bool = Self::is_running(input, state, capabilities);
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
    let is_sprinting: bool = Self::is_sprinting(toggle, state, capabilities);
    let crouch: f32 = if is_crouched { self.crouch } else { 1.0 };
    let climb: f32 = if state.is_climbing() { self.climb } else { 1.0 };
    let sprint: f32 = if is_sprinting { self.sprint } else { 1.0 };
    let strafe: f32 = if side == 0.0 || is_crouched {
      1.0
    } else if is_sprinting {
      self.sprint_strafe
    } else if is_running {
      self.run_strafe
    } else {
      self.walk_strafe
    };

    self.walk_accel * pace * crouch * climb * sprint * strafe
  }

  /// Returns whether the actor sprints: `toggle` on, standing, and allowed to run and sprint (`CanSprint`).
  fn is_sprinting(toggle: MovementSprint, state: &WalkState, capabilities: MovementCapabilities) -> bool {
    toggle.is_on()
      && state.stance == WalkStance::Standing
      && Self::can_run(state, capabilities)
      && capabilities.can_sprint
  }

  /// Returns whether the actor runs: accelerate not held and running allowed.
  fn is_running(input: &MovementInputState, state: &WalkState, capabilities: MovementCapabilities) -> bool {
    !input.is_held(MovementAction::Accel) && Self::can_run(state, capabilities)
  }

  /// Returns whether running is allowed: not climbing (`isActorAccelerated`), not leaning (`CanRun`), and permitted by
  /// `capabilities` (`CanAccelerate`).
  fn can_run(state: &WalkState, capabilities: MovementCapabilities) -> bool {
    !state.is_climbing() && state.lean.is_none() && capabilities.can_run
  }

  fn get_pace(
    input: &MovementInputState,
    state: &WalkState,
    toggle: MovementSprint,
    capabilities: MovementCapabilities,
  ) -> WalkPace {
    if state.stance != WalkStance::Standing {
      WalkPace::Crouch
    } else if Self::is_sprinting(toggle, state, capabilities) {
      WalkPace::Sprint
    } else if Self::is_running(input, state, capabilities) {
      WalkPace::Run
    } else {
      WalkPace::Walk
    }
  }

  /// Returns the activity stamina spends for: moving at `pace`, or standing without a move key or below the standing
  /// speed (`mcAnyMove`).
  fn get_activity(pace: WalkPace, direction: Vec3, speed: f32) -> StaminaActivity {
    if direction == Vec3::ZERO || speed < Self::STANDING_SPEED {
      return StaminaActivity::Standing;
    }

    match pace {
      WalkPace::Walk | WalkPace::Crouch => StaminaActivity::Walking,
      WalkPace::Run => StaminaActivity::Running,
      WalkPace::Sprint => StaminaActivity::Sprinting,
    }
  }
}
