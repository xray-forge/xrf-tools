use std::f32::consts::FRAC_PI_4;

use xrf_error::XrfResult;
use xrf_game_objects::{StateDigest, StateHasher};
use xrf_game_vitals::{Stamina, StaminaActivity};
use xrf_math::glam::Vec3;
use xrf_physics::{
  CharacterControllerId, CharacterControllerSettings, CharacterControllerState, GroundState, PhysicsWorld,
};

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::collision::collision_material::CollisionMaterial;
use crate::collision::collision_materials::CollisionMaterials;
use crate::event::movement_crash::MovementCrash;
use crate::event::movement_event::MovementEvent;
use crate::event::movement_jump::MovementJump;
use crate::event::movement_landing::MovementLanding;
use crate::input::movement_action::MovementAction;
use crate::input::movement_input_state::MovementInputState;
use crate::ladder::ladder_climber::LadderClimber;
use crate::ladder::walk_ladder::WalkLadder;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::walk_context::WalkContext;
use crate::mode::walk_pace::WalkPace;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;

/// On-foot movement like X-Ray's actor: move along the ground facing the view, running unless accel walks; a toggled
/// sprint runs faster; up jumps; down crouches, low with accel; a lean key leans from cover, walking; a ladder looked
/// at and walked into is climbed. The control acceleration is `walk_accel` times the pace factors
/// (`g_cl_CheckControls`), and speed is capped at a tenth of it (`SetMaximumVelocity`). Defaults are Anomaly's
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
  /// Ladder climbing factor (`climb_coef`).
  pub climb: f32,
  /// Strafe factor walking (`walk_strafe_coef`), applied to any move with a sideways key held, diagonals included, but
  /// never crouched; `run_strafe` is `run_strafe_coef` and `sprint_strafe` is `sprint_strafe_coef`. 1 when unset, as in
  /// Call of Pripyat and Anomaly.
  pub walk_strafe: f32,
  pub run_strafe: f32,
  pub sprint_strafe: f32,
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
  /// Torso roll of a full lean in radians: X-Ray's quarter turn (`ACTOR_LLOOKOUT_ANGLE`) times its scripts' lookout
  /// factor, 1 unless a script sets it.
  pub lean_angle: f32,
  /// Contact speeds in m/s from which a landing hurts, and at which it takes all health (`ph_crash_speed_min`,
  /// `ph_crash_speed_max`).
  pub crash_speed_min: f32,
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
      // Ours: X-Ray's camera follows the box's height through its own effectors.
      eye_speed: 3.0,
      lean_angle: FRAC_PI_4,
      crash_speed_min: 15.0,
      crash_speed_max: 41.0,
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
      climb,
      walk_strafe,
      run_strafe,
      sprint_strafe,
      air_control,
      jump_speed,
      crouch_height,
      low_height,
      eye_factor,
      eye_speed,
      lean_angle,
      crash_speed_min,
      crash_speed_max,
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
    climb.digest(hasher);
    walk_strafe.digest(hasher);
    run_strafe.digest(hasher);
    sprint_strafe.digest(hasher);
    air_control.digest(hasher);
    jump_speed.digest(hasher);
    crouch_height.digest(hasher);
    low_height.digest(hasher);
    eye_factor.digest(hasher);
    eye_speed.digest(hasher);
    lean_angle.digest(hasher);
    crash_speed_min.digest(hasher);
    crash_speed_max.digest(hasher);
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

  /// Fastest the actor moves in m/s, falling included: X-Ray's character velocity limit (`default_l_limit`, to which
  /// `CPHSimpleCharacter::SetVelocity` shortens a longer velocity).
  const SPEED_LIMIT: f32 = 150.0;

  /// Distance in metres above and below the feet within which ground straight under them counts as stood on.
  const GROUND_PROBE: f32 = 0.1;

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

  /// Moves the actor in the context's physics along `camera`'s heading by the held input for the step, creating it at
  /// the camera's feet when `state` has none, writes what it did to the context's exertion for stamina to spend, and
  /// pushes a jump or a landing to the context's events. Stamina refuses a sprint, a run, a jump or any move as
  /// monolith's does, and a lean refuses a run.
  /// A ladder of the context's the actor touches is held and climbed as `CElevatorState` climbs it: along its run at
  /// the climbing factor, without gravity, standing, walking and never jumping. The camera ends at the actor's upright
  /// eye with its heading kept; the lean bends only the drawn view (`MovementCamera::leaned`).
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses the actor or its move.
  pub(crate) fn step(
    &self,
    camera: &mut MovementCamera,
    input: &mut MovementInputState,
    state: &mut WalkState,
    WalkContext {
      physics,
      ladders,
      stamina,
      step,
      time_factor,
      materials,
      events,
      exertion,
    }: WalkContext<'_>,
  ) -> XrfResult {
    let heading: MovementHeading = camera.get_heading();
    let character: CharacterControllerId = match state.character {
      Some(character) => character,
      None => {
        let eye: f32 = self.get_eye_height(WalkStance::Standing);
        let feet: Vec3 = camera.position - Vec3::Y * eye;
        let character: CharacterControllerId = physics.create_character(&self.character, feet)?;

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
    state.lean_to(input.get_lean(), self.lean_angle, seconds);

    let acceleration: f32 = self.get_acceleration(input, state, stamina);
    // Along the ground, whatever the pitch: yaw turns `+z` towards `+x`, so the right of a heading is its forward
    // turned a quarter further.
    let (sin, cos): (f32, f32) = heading.yaw.sin_cos();
    let forward: Vec3 = Vec3::new(sin, 0.0, cos);
    let right: Vec3 = Vec3::new(cos, 0.0, -sin);
    // A sprint counts a sideways key half, so a sprinting diagonal leans forward (`g_cl_CheckControls`).
    let sideways: f32 = if Self::is_sprinting(input, state, stamina) {
      Self::SPRINT_SIDEWAYS
    } else {
      1.0
    };
    // An exhausted actor's move keys do nothing (`CanMove`).
    let can_move: bool = stamina.can_walk();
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
    state.ladder = WalkLadder::find(state.ladder, ladders, &climber)
      .and_then(|held| held.update(ladders.get(held.index)?, &climber, seconds));

    let climbing: Option<Vec3> = state
      .ladder
      .and_then(|held| held.get_control_direction(ladders.get(held.index)?, &climber));
    // Near a ladder's end, its keys walk the actor towards it along the ground; climbing, they move it along the run.
    let direction: Vec3 = match climbing {
      Some(towards) if !state.is_climbing() => Vec3::new(towards.x, 0.0, towards.z).normalize_or_zero(),
      _ => keyed,
    };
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

    // Climbing goes as fast as the keys push, along the ladder: no gravity, no inertia (`clbClimbingUp`).
    // todo: hold the view's yaw within reach of the ladder's front while climbing, as `cam_SetLadder` clamps it.
    let climb: Option<Vec3> = state
      .is_climbing()
      .then(|| climbing.unwrap_or(Vec3::ZERO) * climber.control.length() * Self::SPEED_PER_ACCELERATION);

    if let Some(climb) = climb {
      state.ground_velocity = Vec3::new(climb.x, 0.0, climb.z);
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

        if is_jump_held && can_move && stamina.can_jump() && Self::can_jump(state) {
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

    // The speed it meets the ground at, before the ground stops it.
    let impact: f32 = (-state.fall).max(0.0);
    // A long fall stops gaining speed at the cap, and the fall then keeps the speed the feet went down at.
    let pushed: Vec3 = (state.ground_velocity + Vec3::Y * state.fall).clamp_length_max(Self::SPEED_LIMIT);
    // The held ladder stands in the way as its shell does, which the level's collision lacks.
    let velocity: Vec3 = match state.ladder.and_then(|held| ladders.get(held.index)) {
      Some(ladder) => ladder.block(&climber, pushed, seconds),
      None => pushed,
    };

    state.ground_velocity = Vec3::new(velocity.x, 0.0, velocity.z);

    let after: CharacterControllerState = physics.move_character(character, velocity, seconds)?;
    // Falling is never faster than the feet went down: ground that holds the actor, however steep it reads, keeps
    // gravity from building speed the actor cannot use, while a slide keeps the speed it slid at.
    if state.fall < 0.0 {
      state.fall = state.fall.max(((after.feet.y - before.feet.y) / seconds).min(0.0));
    }

    // Ground the capsule only touches at its edge would drop an actor stood back there, so only ground under the feet
    // counts.
    if after.ground == GroundState::OnGround
      && physics
        .find_ground(after.feet + Vec3::Y * Self::GROUND_PROBE, 2.0 * Self::GROUND_PROBE)?
        .is_some()
    {
      state.ground_feet = Some(after.feet);
    }

    // A ladder holds the actor up as ground does (`peAtWall`), and leaves it no speed to fall at.
    if climb.is_some() {
      state.fall = 0.0;
      state.air_time = 0.0;
      state.is_falling = false;
    } else if let Some(landing) = state.track_air(&after, impact, seconds) {
      let slide: f32 = state.ground_velocity.length();

      events.push(MovementEvent::Landing(MovementLanding {
        crash: self.get_crash((impact, slide), (&after, materials)),
        ..landing
      }));
    }

    let eye: f32 = self.get_eye_height(state.stance);
    let pace: WalkPace = Self::get_pace(input, state, stamina);
    let speed: f32 = climb.map_or(state.ground_velocity.length(), Vec3::length);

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

    Ok(())
  }

  /// `UpdateStaticDamage` and `UpdateCollisionDamage` for a landing at `fall` m/s down and `slide` along the ground on
  /// what `after` stands on and in: the fastest any material counts its contact at, past the least crash speed, as a
  /// share of the way to the most. Monolith counts every contact a step; only a landing nears the least speed.
  fn get_crash(
    &self,
    (fall, slide): (f32, f32),
    (after, materials): (&CharacterControllerState, &CollisionMaterials),
  ) -> Option<MovementCrash> {
    let (speed, material): (f32, CollisionMaterial) = [after.ground_material, after.passable_material]
      .into_iter()
      .flatten()
      .map(|id| materials.get(id))
      .map(|material| (material.get_contact_speed((fall, slide)), material))
      .max_by(|a, b| a.0.total_cmp(&b.0))?;

    (speed > self.crash_speed_min).then(|| MovementCrash {
      power: (speed - self.crash_speed_min) / (self.crash_speed_max - self.crash_speed_min),
      speed,
      is_injurious: material.is_injurious,
    })
  }

  /// Returns whether a standing actor may jump (`CActor::CanJump`): standing up, the jump key released since the last
  /// jump or landing, and the wait after it over.
  fn can_jump(state: &WalkState) -> bool {
    state.stance == WalkStance::Standing && !state.is_jump_latched && state.jump_wait <= 0.0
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
    // A ladder stands the actor up and keeps it standing (`mcClimb`).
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

  /// Returns the control acceleration for the held input, scaling `walk_accel` as `g_cl_CheckControls` does: running
  /// unless accel, back factors backwards, crouch, climb, strafe and sprint factors. Sprint holds only while running
  /// forward standing off a ladder and is toggled off otherwise, except while a released crouch waits for room to
  /// stand.
  fn get_acceleration(&self, input: &mut MovementInputState, state: &WalkState, stamina: &Stamina) -> f32 {
    let forward: f32 = input.get_axis(MovementAction::Forward, MovementAction::Back);
    let side: f32 = input.get_axis(MovementAction::Right, MovementAction::Left);
    let is_crouched: bool = state.stance != WalkStance::Standing;
    let is_running: bool = Self::is_running(input, state, stamina);
    let is_standing_up: bool = is_crouched && !input.is_held(MovementAction::Down);

    // The toggle follows the keys alone: limping or winded keeps it for when stamina returns.
    let is_sprint_kept: bool =
      forward > 0.0 && !input.is_held(MovementAction::Accel) && !is_crouched && !state.is_climbing();

    if !is_sprint_kept && !is_standing_up {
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
    let is_sprinting: bool = Self::is_sprinting(input, state, stamina);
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

  /// Share of a sideways key a sprint counts (`g_cl_CheckControls`).
  const SPRINT_SIDEWAYS: f32 = 0.5;

  /// Returns whether the sprint factor applies: toggled on, standing, and both a run and stamina allowing a sprint
  /// (`CanSprint`). A toggle kept through a crouch waiting to stand, a lean, or while winded adds nothing until they
  /// pass.
  fn is_sprinting(input: &MovementInputState, state: &WalkState, stamina: &Stamina) -> bool {
    input.is_sprinting()
      && state.stance == WalkStance::Standing
      && Self::can_run(state, stamina)
      && stamina.can_sprint()
  }

  /// Returns whether the actor runs: accel not held and running allowed.
  fn is_running(input: &MovementInputState, state: &WalkState, stamina: &Stamina) -> bool {
    !input.is_held(MovementAction::Accel) && Self::can_run(state, stamina)
  }

  /// Returns whether running is allowed: not climbing (`isActorAccelerated`), not leaning (`CanRun`) and stamina not
  /// limping (`CanAccelerate`).
  fn can_run(state: &WalkState, stamina: &Stamina) -> bool {
    !state.is_climbing() && state.lean.is_none() && stamina.can_run()
  }

  fn get_pace(input: &MovementInputState, state: &WalkState, stamina: &Stamina) -> WalkPace {
    if state.stance != WalkStance::Standing {
      WalkPace::Crouch
    } else if Self::is_sprinting(input, state, stamina) {
      WalkPace::Sprint
    } else if Self::is_running(input, state, stamina) {
      WalkPace::Run
    } else {
      WalkPace::Walk
    }
  }

  /// Returns what stamina spends for a step at `pace` towards `direction` at `speed`: moving on foot where a move key
  /// moves the actor faster than standing's settling, else standing (`mcAnyMove`, cleared under 0.2 m/s).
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

  /// Speed under which a moving actor counts as standing (`g_cl_ValidateMState`).
  const STANDING_SPEED: f32 = 0.2;
}
