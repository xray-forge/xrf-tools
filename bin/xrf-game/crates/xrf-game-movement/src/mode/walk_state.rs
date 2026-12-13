use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerId, CharacterControllerState, GroundState};

use crate::event::movement_landing::MovementLanding;
use crate::input::movement_lean::MovementLean;
use crate::ladder::walk_ladder::WalkLadder;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::walk_stance::WalkStance;

/// Walking state between steps: the character controller (`None` before walking or after it stops), stance and motion,
/// the jump, fall and landing timers, the lean, the ladder it holds, and the last footing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkState {
  pub character: Option<CharacterControllerId>,
  pub stance: WalkStance,
  /// Ground velocity in m/s, changing at the actor's acceleration.
  pub ground_velocity: Vec3,
  /// Vertical speed in m/s along `+y`: up after a jump, down while falling, zero standing.
  pub fall: f32,
  /// Seconds off the ground since it last stood; zero standing.
  pub air_time: f32,
  /// Whether it has been off the ground long enough to count as falling (`mcFall`), which makes its next touch of
  /// ground a landing.
  pub is_falling: bool,
  /// Seconds left of a landing (`mcLanding`), set by a landing faster than X-Ray's landing speed.
  pub landing: f32,
  /// Seconds standing before another jump is allowed (`m_fJumpTime`).
  pub jump_wait: f32,
  /// Whether the jump key has been held since the last jump or landing, so holding it never jumps again
  /// (`m_bJumpKeyPressed`).
  pub is_jump_latched: bool,
  /// Side the actor leans to (`mstate_real & mcLookout`): the asked side while on its feet, `None` otherwise.
  pub lean: Option<MovementLean>,
  /// Torso roll of the lean in radians, right positive (`r_torso_tgt_roll`), easing to the lean's angle.
  pub lean_roll: f32,
  /// Ladder the actor holds among the level's, climbing it or by it.
  pub ladder: Option<WalkLadder>,
  /// Control acceleration the keys pushed with at the last step in m/s² (`cam_eff_factor`); zero when no key moves the
  /// actor.
  pub control: f32,
  /// Current eye height over the feet in metres, easing to the stance height.
  pub eye: f32,
  pub footing: Option<MovementFooting>,
  /// Feet where the actor last stood with ground straight under them, `None` before it first stands so; a fall out of
  /// the level stands it back there, or holds it where it fell to when `None`.
  pub ground_feet: Option<Vec3>,
}

impl WalkState {
  /// Seconds off the ground before it counts as falling (`s_fFallTime`).
  const FALL_TIME: f32 = 0.2;

  /// Contact speed in m/s over which touching ground is a landing (`g_cl_ValidateMState`).
  const LANDING_SPEED: f32 = 4.0;

  /// Seconds a landing lasts (`s_fLandingTime1`).
  const LANDING_TIME: f32 = 0.1;

  /// Seconds after a jump or a landing before the next jump (`s_fJumpTime`).
  pub(crate) const JUMP_WAIT: f32 = 0.3;

  /// Returns whether the actor climbs a ladder, gravity off (`mcClimb`).
  pub fn is_climbing(&self) -> bool {
    self.ladder.is_some_and(|ladder| ladder.climb.is_climbing())
  }

  /// Returns whether the actor jumps, falls or lands (`mcJump`, `mcFall`, `mcLanding`), when X-Ray refuses a lean.
  pub fn is_airborne_or_landing(&self) -> bool {
    self.fall > 0.0 || self.is_falling || self.landing > 0.0
  }

  /// Leans to `wanted` unless jumping, falling or landing, and eases the roll towards `angle` radians that side, or
  /// upright, over `seconds`. The roll closes four times the eye height's share of the gap a second
  /// (`angle_inertion_var` with `CurrentHeight * PI_MUL_2` over `PI_DIV_2`).
  pub(crate) fn lean_to(&mut self, wanted: Option<MovementLean>, angle: f32, seconds: f32) {
    self.lean = wanted.filter(|_| !self.is_airborne_or_landing());

    let target: f32 = self.lean.map_or(0.0, |lean| lean.get_sign() * angle);
    let share: f32 = (Self::LEAN_RATE * self.eye * seconds).min(1.0);

    self.lean_roll += (target - self.lean_roll) * share;
  }

  /// Share of the lean's gap closed a second per metre of eye height.
  const LEAN_RATE: f32 = 4.0;

  /// Counts the time off the ground after a move ending `after`, met at `impact` m/s downwards, over `seconds`. Returns
  /// the landing where a fall touches ground, which latches the jump key and starts the jump wait as X-Ray's touch
  /// does; one faster than the landing speed also holds a landing.
  pub(crate) fn track_air(
    &mut self,
    after: &CharacterControllerState,
    impact: f32,
    seconds: f32,
  ) -> Option<MovementLanding> {
    if after.ground != GroundState::OnGround {
      self.air_time += seconds;
      self.is_falling |= self.air_time >= Self::FALL_TIME;

      return None;
    }

    let was_falling: bool = std::mem::take(&mut self.is_falling);

    self.air_time = 0.0;

    if !was_falling {
      return None;
    }

    self.is_jump_latched = true;
    self.jump_wait = Self::JUMP_WAIT;

    if impact > Self::LANDING_SPEED {
      self.landing = Self::LANDING_TIME;
    }

    Some(MovementLanding {
      feet: after.feet,
      material: after.get_contact_material(),
      speed: impact,
      crash: None,
    })
  }
}

impl StateDigest for WalkState {
  /// Digests whether the actor has a character controller, never its engine number: a world never repeats a number, so
  /// a controller made again in a world rebuilt at a load holds another one though the walk is the same.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      character,
      stance,
      ground_velocity,
      fall,
      air_time,
      is_falling,
      landing,
      jump_wait,
      is_jump_latched,
      lean,
      lean_roll,
      ladder,
      control,
      eye,
      footing,
      ground_feet,
    } = self;

    character.is_some().digest(hasher);
    stance.digest(hasher);
    ground_velocity.digest(hasher);
    fall.digest(hasher);
    air_time.digest(hasher);
    is_falling.digest(hasher);
    landing.digest(hasher);
    jump_wait.digest(hasher);
    is_jump_latched.digest(hasher);
    lean.digest(hasher);
    lean_roll.digest(hasher);
    ladder.digest(hasher);
    control.digest(hasher);
    eye.digest(hasher);
    footing.digest(hasher);
    ground_feet.digest(hasher);
  }
}
