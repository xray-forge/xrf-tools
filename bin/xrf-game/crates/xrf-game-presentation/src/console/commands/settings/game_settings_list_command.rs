use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleContext, ConsoleDeclaration, ConsoleReply};

use crate::console::commands::settings::game_settings_commands::GameSettingsCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `settings list`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSettingsListArguments {
  /// Part of a setting's dotted path; every setting by default
  pub(crate) part: Option<String>,
}

/// `settings list [part]`: lists the settings whose dotted path contains `part`, with their values.
pub(crate) struct GameSettingsListCommand;

impl CommandDeclaration for GameSettingsListCommand {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some(GameSettingsCommands::SETTINGS);
  const ABOUT: &'static str = "lists the variables, or only those whose name contains the part";

  type Availability = Release;
  type Arguments = GameSettingsListArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameSettingsListCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameSettingsListArguments) -> ConsoleReply {
    let part: String = arguments.part.unwrap_or_default();
    let lines: Vec<String> = state
      .list_variables()
      .iter()
      .filter(|variable| variable.name.contains(&part))
      .map(|variable| format!("{} = {}", variable.name, variable.value))
      .collect();

    ConsoleReply::Now(if lines.is_empty() {
      ConsoleAnswer::fail(format!("No variable's name holds '{part}'"))
    } else {
      ConsoleAnswer::succeed(lines)
    })
  }
}
