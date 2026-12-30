use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameEffectCommand, GameWorldCommand};

use crate::console::commands::effects::game_effect_commands::GameEffectCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `effects remove`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameEffectRemoveArguments {
  /// Name of the effect's definition
  pub(crate) effect: String,
  /// Id of the living creature, as `find` shows it; the player by default
  pub(crate) creature: Option<u64>,
}

/// `effects remove <effect> [creature]`: takes an effect off a creature, whatever put it on. Goes through the loop, so
/// it is recorded, and refused during replays.
pub(crate) struct GameEffectRemoveCommand;

impl CommandDeclaration for GameEffectRemoveCommand {
  const NAME: &'static str = "remove";
  const GROUP: Option<&'static str> = Some(GameEffectCommands::EFFECTS);
  const ABOUT: &'static str = "takes an effect off a creature with all its stacks, whatever put it on. An effect \
    that is not on changes nothing";

  type Availability = Development;
  type Arguments = GameEffectRemoveArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameEffectRemoveCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameEffectRemoveArguments) -> ConsoleReply {
    let GameEffectRemoveArguments { effect, creature } = arguments;

    GameEffectCommands::send(line, creature, |creature| {
      let told: String = format!("is told to lose effect '{effect}'");

      (
        GameWorldCommand::ChangeEffects(GameEffectCommand::Remove { creature, effect }),
        told,
      )
    })
  }
}
