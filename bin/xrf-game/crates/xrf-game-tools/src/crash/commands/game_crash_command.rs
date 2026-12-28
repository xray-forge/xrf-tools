use serde::{Deserialize, Serialize};
use xrf_crash::DeliberateCrash;
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;

/// Arguments of `crash`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameCrashArguments {
  /// Way to crash
  #[argument(choice)]
  pub(crate) kind: DeliberateCrash,
}

/// `crash <kind>`: crashes the game on purpose, to check its crash report and dump.
pub(crate) struct GameCrashCommand;

impl CommandDeclaration for GameCrashCommand {
  const NAME: &'static str = "crash";
  const ABOUT: &'static str = "crashes the game on purpose, losing what is not saved, to check the crash report: by a \
    Rust panic, a write to unmapped memory, an abort of the C runtime or a stack overflow";

  type Availability = Development;
  type Arguments = GameCrashArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameCrashCommand {
  fn run(_line: &mut GameToolsLine<'_>, arguments: GameCrashArguments) -> ConsoleReply {
    log::warn!("Crashing on purpose: {:?}", arguments.kind);
    log::logger().flush();

    arguments.kind.crash()
  }
}
