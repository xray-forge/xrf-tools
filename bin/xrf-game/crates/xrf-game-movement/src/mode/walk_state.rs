use xrf_error::XrfResult;
use xrf_game_contract::MovementLean;
use xrf_game_serialization::{StateHandle, StateSerialize};
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerId, CharacterControllerState, GroundState};

use crate::event::movement_landing::MovementLanding;
use crate::ladder::walk_ladder::WalkLadder;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::walk_stance::WalkStance;

/// Walking state between steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct WalkState {
  /// Physics character; `None` before walking and after it stops.
  ///
  /// Saves and digests record only whether it is held, never its engine number: a world never repeats a number, so a
  /// character created again by a load has another one for the same walk.
  pub character: StateHandle<CharacterControllerId>,
  pub stance: WalkStance,
  /// Vertical speed in m/s along `+y`: up after a jump, down while falling, zero standing.
  pub fall: f32,
  /// Seconds off the ground; zero standing.
  pub air_time: f32,
  /// Whether the actor has been off the ground long enough to count as falling (`mcFall`), so its next touch of ground
  /// is a landing.
  pub is_falling: bool,
  /// Seconds left of a landing (`mcLanding`), set by one faster than X-Ray's landing speed.
  pub landing: f32,
  /// Seconds of standing left before another jump is allowed (`m_fJumpTime`).
  pub jump_wait: f32,
  /// Whether the jump key has been held since the last jump or landing, which blocks another jump
  /// (`m_bJumpKeyPressed`).
  pub is_jump_latched: bool,
  /// Side the actor leans to (`mstate_real & mcLookout`); `None` upright or while airborne or landing.
  pub lean: Option<MovementLean>,
  /// Torso roll of the lean in radians, right positive (`r_torso_tgt_roll`), easing toward the lean's angle or as much
  /// of it as the level allows.
  pub lean_roll: f32,
  /// Ladder the actor holds among the level's.
  pub ladder: Option<WalkLadder>,
  /// Control acceleration of the keys at the last step in m/s² (`cam_eff_factor`); zero when no key moves the actor.
  pub control: f32,
  /// Eye height over the feet in metres, easing toward the stance height.
  pub eye: f32,
  pub footing: Option<MovementFooting>,
  /// Feet at the last step with ground straight under them; `None` before the first.
  ///
  /// An actor that falls out of the level is placed back there, or held where it is when `None`.
  pub ground_feet: Option<Vec3>,
}

impl WalkState {
  /// Seconds off the ground before the actor counts as falling (`s_fFallTime`).
  const FALL_TIME: f32 = 0.2;

  /// Contact speed in m/s above which touching ground holds a landing (`g_cl_ValidateMState`).
  const LANDING_SPEED: f32 = 4.0;

  /// Seconds a landing lasts (`s_fLandingTime1`).
  const LANDING_TIME: f32 = 0.1;

  /// Seconds after a jump or a landing before the next jump (`s_fJumpTime`).
  pub(crate) const JUMP_WAIT: f32 = 0.3;

  /// Share of the lean's gap closed per second, per metre of eye height.
  const LEAN_RATE: f32 = 4.0;

  /// Roll in radians under which an easing actor counts as upright, its eye within half a millimetre of it.
  const UPRIGHT_ROLL: f32 = 0.001;

  /// Drops any ladder and adds `rise` m/s to the upward speed.
  pub(crate) fn launch(&mut self, rise: f32) {
    self.ladder = None;
    self.fall += rise;
  }

  /// Returns whether the actor climbs a ladder, gravity off (`mcClimb`).
  pub fn is_climbing(&self) -> bool {
    self.ladder.is_some_and(|ladder| ladder.climb.is_climbing())
  }

  /// Returns whether ground holds the actor.
  pub(crate) fn is_on_ground(&self) -> bool {
    self.air_time == 0.0 && self.fall <= 0.0
  }

  /// Returns whether the actor jumps, falls or lands, when X-Ray refuses a lean (`mcJump`, `mcFall`, `mcLanding`).
  pub fn is_airborne_or_landing(&self) -> bool {
    self.fall > 0.0 || self.is_falling || self.landing > 0.0
  }

  /// Leans to `wanted` unless jumping, falling or landing.
  pub(crate) fn set_lean(&mut self, wanted: Option<MovementLean>) {
    self.lean = wanted.filter(|_| !self.is_airborne_or_landing());
  }

  /// Eases the roll over `seconds` toward the lean, or upright, within the roll `find_limit` allows for a side.
  ///
  /// A roll past its side's limit is cut to it at once. The share of the gap closed per second is four times the eye
  /// height in metres (`angle_inertion_var` with `CurrentHeight * PI_MUL_2` over `PI_DIV_2`). An upright actor without
  /// a lean needs no limit.
  ///
  /// # Errors
  ///
  /// Returns an error when `find_limit` does.
  pub(crate) fn ease_lean(
    &mut self,
    seconds: f32,
    mut find_limit: impl FnMut(MovementLean) -> XrfResult<f32>,
  ) -> XrfResult {
    let wanted: Option<(MovementLean, f32)> = match self.lean {
      Some(lean) => Some((lean, find_limit(lean)?)),
      None => None,
    };
    let target: f32 = wanted.map_or(0.0, |(lean, limit)| lean.get_sign() * limit);
    let share: f32 = (Self::LEAN_RATE * self.eye * seconds).min(1.0);

    self.lean_roll += (target - self.lean_roll) * share;

    // The current side differs from the wanted one while the actor straightens or changes sides.
    let rolled: MovementLean = if self.lean_roll < 0.0 {
      MovementLean::Left
    } else {
      MovementLean::Right
    };
    let limit: f32 = match wanted {
      Some((lean, limit)) if lean == rolled => limit,
      _ if self.lean_roll.abs() <= Self::UPRIGHT_ROLL => return Ok(()),
      _ => find_limit(rolled)?,
    };

    self.lean_roll = self.lean_roll.clamp(-limit, limit);

    Ok(())
  }

  /// Counts the time off the ground over `seconds` and returns the landing when a fall ends on the ground.
  ///
  /// `after` is the state after the move and `impact` its downward speed in m/s. A landing latches the jump key and
  /// starts the jump wait, as in X-Ray, and one over the landing speed also holds a landing.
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
