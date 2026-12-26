use std::time::Duration;

use serde::Serialize;
use xrf_game_contract::MovementAction;
use xrf_game_loop::{LoopClock, LoopFrame};
use xrf_game_movement::{MovementMode, WalkPace, WalkStance};
use xrf_game_state::GameFrame;
use xrf_physics::GroundState;

/// Movement of the player as agents read it, from the last two loop frames.
///
/// The speed is the distance between the two frames' feet positions, vertical motion included, over their ticks of 10
/// ms. When it cannot be measured it is null, and `speedAbsent` holds the reason.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameMovementReading {
  /// Movement mode: `walk`, or `fly` through everything.
  pub(crate) mode: &'static str,
  /// Whether the player flies through everything.
  pub(crate) is_noclip: bool,
  /// Walking stance: `standing`, `crouching` or `crouchingLow`; null in flight.
  pub(crate) stance: Option<&'static str>,
  /// Walking gait: `walk`, `run`, `sprint` or `crouch`; null in flight and before the first walking step.
  pub(crate) gait: Option<&'static str>,
  /// Whether the walking player stands on walkable ground: false in the air or on too steep ground, null in flight and
  /// before the first walking step.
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
  /// Reason for no speed while only one frame is published.
  pub const ONE_FRAME: &'static str = "the loop published one frame yet: a speed needs two";

  /// Reason for no speed when a teleport or a load came between the last two frames.
  pub(crate) const TELEPORTED: &'static str =
    "the player was stood somewhere between the last two frames, a pose, a level entered or a load, not moved there";

  /// Creates the reading of `latest` and the frame before it, which is `latest` itself while only one is published.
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

  /// Returns the feet speed from `previous` to `latest` in metres per second, or the reason there is none.
  fn measure_speed(latest: &LoopFrame<GameFrame>, previous: &LoopFrame<GameFrame>) -> Result<f32, &'static str> {
    // Checked first, as a load may move the latest frame to an earlier tick.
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

  /// Returns the name of `mode` in the reading.
  fn name_mode(mode: MovementMode) -> &'static str {
    match mode {
      MovementMode::Walk => "walk",
      MovementMode::Fly => "fly",
      MovementMode::NavWalk => "navWalk",
      MovementMode::Falling => "falling",
      MovementMode::Down => "down",
    }
  }

  /// Returns the name of `stance` in the reading.
  fn name_stance(stance: WalkStance) -> &'static str {
    match stance {
      WalkStance::Standing => "standing",
      WalkStance::Crouching => "crouching",
      WalkStance::CrouchingLow => "crouchingLow",
    }
  }

  /// Returns the name of `gait` in the reading.
  fn name_gait(gait: WalkPace) -> &'static str {
    match gait {
      WalkPace::Walk => "walk",
      WalkPace::Run => "run",
      WalkPace::Sprint => "sprint",
      WalkPace::Crouch => "crouch",
    }
  }
}
