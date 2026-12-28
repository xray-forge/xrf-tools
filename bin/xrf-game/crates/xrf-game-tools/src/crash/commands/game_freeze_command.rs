use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;

/// Arguments of `freeze`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameFreezeArguments {
  /// Seconds to stand still, above 0 and at most 120
  #[argument(above = 0.0, max = GameFreezeCommand::LIMIT)]
  pub(crate) seconds: f32,
}

/// `freeze <seconds>`: stops the main thread on purpose, to check the freeze report.
pub(crate) struct GameFreezeCommand;

impl GameFreezeCommand {
  /// Longest freeze, in seconds.
  const LIMIT: f32 = 120.0;
}

impl CommandDeclaration for GameFreezeCommand {
  const NAME: &'static str = "freeze";
  const ABOUT: &'static str = "stops the main thread for the seconds, at most 120, to check the freeze report, which a \
    run saves once a thread stands still for 20 s. The window does not answer meanwhile";

  type Availability = Development;
  type Arguments = GameFreezeArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameFreezeCommand {
  fn run(_line: &mut GameToolsLine<'_>, arguments: GameFreezeArguments) -> ConsoleReply {
    // The declared bounds refuse an earlier line, but a call may carry any number.
    let Ok(freeze) = Duration::try_from_secs_f32(arguments.seconds.min(Self::LIMIT)) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!("'{}' is no time", arguments.seconds)));
    };

    log::warn!("Freezing on purpose for {freeze:?}");
    thread::sleep(freeze);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!(
      "The main thread stood still for {freeze:?}"
    )]))
  }
}
