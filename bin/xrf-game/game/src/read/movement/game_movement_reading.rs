use std::time::Duration;

use serde::Serialize;
use xrf_game_loop::{LoopClock, LoopFrame};
use xrf_game_movement::{MovementAction, MovementMode, WalkPace, WalkStance};
use xrf_physics::PhysicsGround;

use crate::state::game_frame::GameFrame;

/// The player's movement as an agent reads it from the loop's last two frames: the mode (`walk` or `fly`, flying being
/// noclip), a walking actor's stance, gait and whether it stands on the ground (null in flight), its speed, and the
/// movement actions the loop holds. The speed is the distance the feet moved between the frame before the latest and
/// the latest, in metres, over the ticks between them at the loop's tick length (10 ms at its 100 ticks a second): what
/// the actor moved over its last tick, vertical motion included, 0 standing still. Where it cannot be told, it is null
/// and `speedAbsent` says why.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameMovementReading {
  /// Which way the player moves: `walk`, or `fly` through everything.
  pub mode: &'static str,
  /// Whether the player flies through everything, as `noclip` switches it: flying is the game's noclip.
  pub is_noclip: bool,
  /// How the walking actor holds itself: `standing`, `crouching` or `crouchingLow`; null in flight.
  pub stance: Option<&'static str>,
  /// How the walking actor moves along the ground: `walk`, `run`, `sprint` or `crouch`; null in flight and before
  /// walking first stepped.
  pub gait: Option<&'static str>,
  /// Whether the walking actor stands on ground it can walk on, as the physics world tells it: false in the air and on
  /// ground too steep to stand on; null in flight and before walking first stepped.
  pub is_on_ground: Option<bool>,
  /// How fast the feet moved over the last tick, in metres a second; null where it cannot be told.
  pub speed_m_per_s: Option<f32>,
  /// Why the speed is null, null where it was measured.
  pub speed_absent: Option<&'static str>,
  /// The movement actions the loop holds (`forward`, `back`, `left`, `right`, `up`, `down`, `accel`, `sprint`), in that
  /// order; empty where none is.
  pub held: Vec<MovementAction>,
}

impl GameMovementReading {
  /// Why there is no speed while the loop published a single frame.
  pub(crate) const ONE_FRAME: &'static str = "the loop published one frame yet: a speed needs two";

  /// Why there is no speed where the camera was stood somewhere between the last two frames.
  pub(crate) const TELEPORTED: &'static str =
    "the player was stood somewhere between the last two frames, a pose or a level entered, not moved there";

  /// The reading of `latest` and `previous`, the frame the loop published before it, or `latest` itself while it
  /// published one.
  pub(crate) fn of(latest: &LoopFrame<GameFrame>, previous: &LoopFrame<GameFrame>) -> Self {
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
        .map(|ground| ground == PhysicsGround::Standing),
      speed_m_per_s: speed.ok(),
      speed_absent: speed.err(),
      held: MovementAction::ALL
        .into_iter()
        .filter(|action| frame.held.is_held(*action))
        .collect(),
    }
  }

  /// The feet's distance from `previous` to `latest` over the ticks between them, in metres a second; why not where
  /// they are one frame, or where the player was stood somewhere between them.
  fn measure_speed(latest: &LoopFrame<GameFrame>, previous: &LoopFrame<GameFrame>) -> Result<f32, &'static str> {
    let ticks: u64 = latest.tick.saturating_sub(previous.tick);

    if ticks == 0 {
      return Err(Self::ONE_FRAME);
    }

    if !latest.state.is_moved_on_from(&previous.state) {
      return Err(Self::TELEPORTED);
    }

    let tick: Duration = Duration::from_secs(1) / LoopClock::DEFAULT_TICK_RATE;
    let span: Duration = tick.saturating_mul(u32::try_from(ticks).unwrap_or(u32::MAX));

    Ok(latest.state.feet.distance(previous.state.feet) / span.as_secs_f32())
  }

  /// A mode as the reading names it.
  fn name_mode(mode: MovementMode) -> &'static str {
    match mode {
      MovementMode::Walk => "walk",
      MovementMode::Fly => "fly",
    }
  }

  /// A stance as the reading names it.
  fn name_stance(stance: WalkStance) -> &'static str {
    match stance {
      WalkStance::Standing => "standing",
      WalkStance::Crouching => "crouching",
      WalkStance::CrouchingLow => "crouchingLow",
    }
  }

  /// A gait as the reading names it.
  fn name_gait(gait: WalkPace) -> &'static str {
    match gait {
      WalkPace::Walk => "walk",
      WalkPace::Run => "run",
      WalkPace::Sprint => "sprint",
      WalkPace::Crouch => "crouch",
    }
  }
}
