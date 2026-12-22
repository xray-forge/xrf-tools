use std::time::Duration;

use serde::Serialize;
use xrf_game_contract::MovementAction;
use xrf_game_loop::{LoopClock, LoopFrame};
use xrf_game_movement::{MovementMode, WalkPace, WalkStance};
use xrf_game_state::GameFrame;
use xrf_physics::GroundState;

/// Player movement as agents read it from the last two loop frames: mode, walking stance, gait and ground contact,
/// speed and held actions. Speed is the feet distance between the two frames over their ticks (10 ms each), vertical
/// motion included; null with `speedAbsent` saying why when it cannot be measured.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMovementReading {
  /// Movement mode: `walk`, or `fly` through everything.
  pub(crate) mode: &'static str,
  /// Whether the player flies through everything, as `noclip` switches it.
  pub(crate) is_noclip: bool,
  /// Walking stance: `standing`, `crouching` or `crouchingLow`; null in flight.
  pub(crate) stance: Option<&'static str>,
  /// Walking gait: `walk`, `run`, `sprint` or `crouch`; null in flight and before the first walking step.
  pub(crate) gait: Option<&'static str>,
  /// Whether the walking actor stands on walkable ground per physics; false in the air or on too steep ground, null in
  /// flight and before the first walking step.
  pub(crate) is_on_ground: Option<bool>,
  /// Feet speed over the last tick in metres per second; null when it cannot be measured.
  pub(crate) speed_m_per_s: Option<f32>,
  /// Reason the speed is null; null when it was measured.
  pub(crate) speed_absent: Option<&'static str>,
  /// Held movement actions in the order `forward`, `back`, `left`, `right`, `up`, `down`, `accel`, `sprint`,
  /// `lean_left`, `lean_right`; empty when none.
  pub(crate) held: Vec<MovementAction>,
}

impl GameMovementReading {
  /// Reason there is no speed while the loop has published only one frame.
  pub const ONE_FRAME: &'static str = "the loop published one frame yet: a speed needs two";

  /// Reason there is no speed when the camera was teleported between the last two frames, or a load put in place.
  pub(crate) const TELEPORTED: &'static str =
    "the player was stood somewhere between the last two frames, a pose, a level entered or a load, not moved there";

  /// Creates the reading of `latest` and `previous`, the frame before it, or `latest` itself while only one was
  /// published.
  pub fn of(latest: &LoopFrame<GameFrame>, previous: &LoopFrame<GameFrame>) -> Self {
    let frame: &GameFrame = &latest.state;
    let is_walking: bool = frame.mode == MovementMode::Walk;
    let speed: Result<f32, &'static str> = Self::measure_speed(latest, previous);

    Self {
      mode: Self::name_mode(frame.mode),
      is_noclip: frame.mode == MovementMode::Fly,
      stance: is_walking.then(|| Self::name_stance(frame.stance)),
      gait: frame.gait.filter(|_| is_walking).map(Self::name_gait),
      is_on_ground: frame
        .ground
        .filter(|_| is_walking)
        .map(|ground| ground == GroundState::OnGround),
      speed_m_per_s: speed.ok(),
      speed_absent: speed.err(),
      held: MovementAction::ALL
        .into_iter()
        .filter(|action| frame.held.is_held(*action))
        .collect(),
    }
  }

  /// Returns the feet speed from `previous` to `latest` in metres per second, or why there is none (a single frame, or
  /// a teleport or load between them).
  fn measure_speed(latest: &LoopFrame<GameFrame>, previous: &LoopFrame<GameFrame>) -> Result<f32, &'static str> {
    // First, as a load may stand the latest frame at an earlier tick.
    if GameFrame::find_teleport(previous, latest).is_some() {
      return Err(Self::TELEPORTED);
    }

    let ticks: u64 = latest.tick.saturating_sub(previous.tick);

    if ticks == 0 {
      return Err(Self::ONE_FRAME);
    }

    let tick: Duration = Duration::from_secs(1) / LoopClock::DEFAULT_TICK_RATE;
    let span: Duration = tick.saturating_mul(u32::try_from(ticks).unwrap_or(u32::MAX));

    Ok(latest.state.feet.distance(previous.state.feet) / span.as_secs_f32())
  }

  /// Returns the reading name of `mode`.
  fn name_mode(mode: MovementMode) -> &'static str {
    match mode {
      MovementMode::Walk => "walk",
      MovementMode::Fly => "fly",
      MovementMode::NavWalk => "navWalk",
      MovementMode::Falling => "falling",
      MovementMode::Down => "down",
    }
  }

  /// Returns the reading name of `stance`.
  fn name_stance(stance: WalkStance) -> &'static str {
    match stance {
      WalkStance::Standing => "standing",
      WalkStance::Crouching => "crouching",
      WalkStance::CrouchingLow => "crouchingLow",
    }
  }

  /// Returns the reading name of `gait`.
  fn name_gait(gait: WalkPace) -> &'static str {
    match gait {
      WalkPace::Walk => "walk",
      WalkPace::Run => "run",
      WalkPace::Sprint => "sprint",
      WalkPace::Crouch => "crouch",
    }
  }
}
