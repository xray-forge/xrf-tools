//! Walk of the digest and recording tests: the player on foot over the fixtures' floor, its commands by tick and its
//! results.

use std::time::Duration;

use xrf_game_contract::{MovementAction, MovementHeading, MovementInputKind};
use xrf_game_loop::LoopStepper;
use xrf_game_movement::{MovementEvent, MovementInput, MoverEvent};
use xrf_game_objects::ObjectId;
use xrf_game_world::GameWorld;

use crate::fixtures::fixture_states::{STEP, control_command, player_id, walking_state, world_command};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_control_command::GameControlCommand;
use crate::state::game_event::GameEvent;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;
use crate::state::game_world_command::GameWorldCommand;

/// Length of the walk in ticks.
pub const WALK_TICKS: u64 = 1_500;

/// Creates a stepper of the walking game at the game rate.
pub fn walking_stepper() -> LoopStepper<GameState> {
  LoopStepper::new(STEP, walking_state())
}

/// Returns the walk commands of `player` at `tick`: forward from the start and a turn every second by an angle without
/// a short decimal, then a held walk, a sprint, a jump, a flight and a landing.
pub fn walk_at(player: ObjectId, tick: u64) -> Vec<GameCommand> {
  let control = |control: GameControl| {
    control_command(GameControlCommand {
      creature: player.get_raw(),
      control,
    })
  };
  let press = |action: MovementAction, is_pressed: bool| {
    control(GameControl::Input(MovementInput {
      at: Duration::ZERO,
      kind: MovementInputKind::Action { action, is_pressed },
    }))
  };
  let noclip = || world_command(GameWorldCommand::Noclip);
  let mut commands: Vec<GameCommand> = match tick {
    0 => vec![press(MovementAction::Forward, true)],
    250 => vec![press(MovementAction::Accel, true), press(MovementAction::Right, true)],
    400 => vec![press(MovementAction::Accel, false), press(MovementAction::Right, false)],
    500 => vec![press(MovementAction::Sprint, true)],
    510 => vec![press(MovementAction::Sprint, false)],
    700 => vec![press(MovementAction::Up, true)],
    705 => vec![press(MovementAction::Up, false)],
    900 => vec![noclip(), press(MovementAction::Up, true)],
    1_000 => vec![press(MovementAction::Up, false), noclip()],
    1_300 => vec![press(MovementAction::Down, true)],
    _ => Vec::new(),
  };

  if tick % 100 == 50 {
    commands.push(control(GameControl::Face(MovementHeading {
      yaw: (tick as f32).sqrt() / 7.0,
      pitch: -1.0 / 3.0,
    })));
  }

  commands
}

/// Returns the walk commands of `player` at `tick` as a loop takes them: those of the first tick move to the second,
/// because a loop takes no command at the tick its game begins.
pub fn walk_begun_at(player: ObjectId, tick: u64) -> Vec<GameCommand> {
  match tick {
    0 => Vec::new(),
    1 => walk_at(player, 0).into_iter().chain(walk_at(player, 1)).collect(),
    _ => walk_at(player, tick),
  }
}

/// Returns the walk commands of the fixtures' player at `tick` as a loop takes them (`walk_begun_at`).
pub fn begun_commands_at(tick: u64) -> Vec<GameCommand> {
  walk_begun_at(player_id(), tick)
}

/// Returns the walk commands of the fixtures' player at `tick`.
pub fn commands_at(tick: u64) -> Vec<GameCommand> {
  walk_at(player_id(), tick)
}

/// End state of the walk, with the digests and strides on the way.
pub struct Walked {
  /// State digest at each interval, in tick order.
  pub digests: Vec<GameStateDigest>,
  /// Steps of the player's feet.
  pub strides: usize,
  pub world: GameWorld<GameStores>,
  pub progress: GameProgress,
}

/// Steps the walk from a new game, taking a state digest at each interval.
pub fn walk() -> Walked {
  walk_taking(commands_at)
}

/// Steps a new game with the commands of `commands_at` at each tick, taking a state digest at each interval.
pub fn walk_taking(commands_at: impl Fn(u64) -> Vec<GameCommand>) -> Walked {
  let mut stepper: LoopStepper<GameState> = walking_stepper();
  let mut digests: Vec<GameStateDigest> = Vec::new();
  let mut strides: usize = 0;

  for tick in 0..WALK_TICKS {
    let events: Vec<GameEvent> = stepper.step(commands_at(tick)).expect("a step");

    strides += events
      .iter()
      .filter(|event| {
        matches!(
          event,
          GameEvent::Movement(MoverEvent {
            event: MovementEvent::Step(_),
            ..
          })
        )
      })
      .count();

    if stepper.get_time().tick.is_multiple_of(GameStateDigest::INTERVAL) {
      digests.push(GameStateDigest::of(stepper.get_time().tick, stepper.get_state()));
    }
  }

  Walked {
    digests,
    strides,
    world: stepper.get_state().world.clone(),
    progress: stepper.get_state().progress.clone(),
  }
}
