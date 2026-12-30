use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::damage::game_damage_commands::GameDamageCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::damage::game_damage_table_read::GameDamageTableRead;

/// Arguments of `damage table`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameDamageTableArguments {
  /// Id of the creature, as `find` shows it; the player by default
  pub(crate) creature: Option<u64>,
  /// Name of the bone the hit lands on, such as bip01_head; none by default
  pub(crate) bone: Option<String>,
  /// Power of the hit, 1 by default
  #[argument(above = 0.0)]
  pub(crate) power: Option<f32>,
  /// Piercing of the hit against armour, 0 by default
  #[argument(min = 0.0)]
  pub(crate) armor_piercing: Option<f32>,
}

/// `damage table [creature] [bone] [power] [armor_piercing]`: weighs one hit of each damage type on a creature. Read
/// between ticks, in development runs only.
pub(crate) struct GameDamageTableCommand;

impl CommandDeclaration for GameDamageTableCommand {
  const NAME: &'static str = "table";
  const GROUP: Option<&'static str> = Some(GameDamageCommands::DAMAGE);
  const ABOUT: &'static str = "shows what one hit of each damage type would do to a creature now, the player by \
    default: the power after every protection that changes it, the harm, and how many such hits kill. Leaves out \
    scripts, wear, bleeding, the last chance and the chance in a wound's size. Hits nobody";

  type Availability = Development;
  type Arguments = GameDamageTableArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameDamageTableCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameDamageTableArguments) -> ConsoleReply {
    let GameDamageTableArguments {
      creature,
      bone,
      power,
      armor_piercing,
    } = arguments;

    line.ask(GameDamageTableRead {
      creature,
      bone,
      power,
      armor_piercing,
    })
  }
}
