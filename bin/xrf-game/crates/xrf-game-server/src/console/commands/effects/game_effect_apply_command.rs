use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameEffectCommand, GameWorldCommand};

use crate::console::commands::effects::game_effect_commands::GameEffectCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `effects apply`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameEffectApplyArguments {
  /// Name of the effect's definition
  pub(crate) effect: String,
  /// Id of the living creature, as `find` shows it; the player by default
  pub(crate) creature: Option<u64>,
}

/// `effects apply <effect> [creature]`: puts an effect on a creature, by the effect's stacking. Goes through the loop,
/// so it is recorded, and refused during replays.
pub(crate) struct GameEffectApplyCommand;

impl CommandDeclaration for GameEffectApplyCommand {
  const NAME: &'static str = "apply";
  const GROUP: Option<&'static str> = Some(GameEffectCommands::EFFECTS);
  const ABOUT: &'static str = "puts an effect on a creature, as an item that names the effect does, by the \
    effect's own stacking";

  type Availability = Development;
  type Arguments = GameEffectApplyArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameEffectApplyCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameEffectApplyArguments) -> ConsoleReply {
    let GameEffectApplyArguments { effect, creature } = arguments;

    GameEffectCommands::send(line, creature, |creature| {
      let told: String = format!("is told to take effect '{effect}'");

      (
        GameWorldCommand::ChangeEffects(GameEffectCommand::Apply { creature, effect }),
        told,
      )
    })
  }
}
