use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameAttributeCommand, GameWorldCommand};

use crate::console::commands::effects::game_effect_commands::GameEffectCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `attributes set`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameAttributeSetArguments {
  /// Name of a stored attribute, such as satiety, radiation or alcohol
  pub(crate) attribute: String,
  /// New value, limited to the attribute's range
  pub(crate) value: f32,
  /// Id of the living creature, as `find` shows it; the player by default
  pub(crate) creature: Option<u64>,
}

/// `attributes set <attribute> <value> [creature]`: sets the base value of a stored attribute, beneath the modifiers of
/// effects. Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameAttributeSetCommand;

impl CommandDeclaration for GameAttributeSetCommand {
  const NAME: &'static str = "set";
  const GROUP: Option<&'static str> = Some(GameEffectCommands::ATTRIBUTES);
  const ABOUT: &'static str = "sets the stored value of a creature's attribute, such as how fed, irradiated or drunk \
    it is. The modifiers of its effects still apply";

  type Availability = Development;
  type Arguments = GameAttributeSetArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameAttributeSetCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameAttributeSetArguments) -> ConsoleReply {
    let GameAttributeSetArguments {
      attribute,
      value,
      creature,
    } = arguments;

    GameEffectCommands::send(line, creature, |creature| {
      let told: String = format!("is told to set its {attribute} to {value}, within its range");

      (
        GameWorldCommand::SetAttribute(GameAttributeCommand {
          creature,
          attribute,
          value,
        }),
        told,
      )
    })
  }
}
