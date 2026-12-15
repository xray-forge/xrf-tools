use std::time::Instant;

use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::{GameCameraPoseArguments, GameCameraPoseCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::control::game_control_pose::GameControlPose;

/// `camera pose` as the game runs it, declared in the wire as the bridge offers it: a console line and the bridge's
/// `game_pose` call, run through `execute_values`, both stand the pose its arguments name (`GameControlPose::stand`).
impl ConsoleDeclaration<GameConsoleFamily> for GameCameraPoseCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameCameraPoseArguments) -> ConsoleReply {
    GameControlPose::from(arguments).stand(state, Instant::now())
  }
}
