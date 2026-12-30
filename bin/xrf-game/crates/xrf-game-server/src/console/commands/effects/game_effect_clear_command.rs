use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameEffectCommand, GameWorldCommand};

use crate::console::commands::effects::game_effect_commands::GameEffectCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `effects clear`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameEffectClearArguments {
  /// Id of the living creature, as `find` shows it; the player by default
  pub(crate) creature: Option<u64>,
}

/// `effects clear [creature]`: takes every effect off a creature. Goes through the loop, so it is recorded, and refused
/// during replays.
pub(crate) struct GameEffectClearCommand;

impl CommandDeclaration for GameEffectClearCommand {
  const NAME: &'static str = "clear";
  const GROUP: Option<&'static str> = Some(GameEffectCommands::EFFECTS);
  const ABOUT: &'static str = "takes every effect off a creature, whatever put them on";

  type Availability = Development;
  type Arguments = GameEffectClearArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameEffectClearCommand {
  fn run(
    line: &mut GameServerLine<'_>,
    GameEffectClearArguments { creature }: GameEffectClearArguments,
  ) -> ConsoleReply {
    GameEffectCommands::send(line, creature, |creature| {
      (
        GameWorldCommand::ChangeEffects(GameEffectCommand::RemoveAll { creature }),
        String::from("is told to lose every effect"),
      )
    })
  }
}
