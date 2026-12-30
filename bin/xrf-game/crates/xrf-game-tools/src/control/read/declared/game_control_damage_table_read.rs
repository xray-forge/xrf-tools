use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_server::GameDamageTableRead;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Arguments of `damage_table`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameControlDamageTableArguments {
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

/// `damage_table`: one hit of each damage type weighed on a creature, as `damage table` shows it.
pub(crate) struct GameControlDamageTableRead;

impl CommandDeclaration for GameControlDamageTableRead {
  const NAME: &'static str = "damage_table";
  const ABOUT: &'static str = "what one hit of each damage type would do to a creature now: the power after each \
    protection that changes it (`steps`), the harm, and `hitsToKill`. Leaves out scripts, wear, bleeding, the \
    last chance and the chance in a wound's size. Hits nobody";

  type Availability = Release;
  type Arguments = GameControlDamageTableArguments;
}

impl GameReadDeclaration for GameControlDamageTableRead {
  fn run(line: &mut GameReadLine<'_>, arguments: GameControlDamageTableArguments) -> GameReadReply {
    let GameControlDamageTableArguments {
      creature,
      bone,
      power,
      armor_piercing,
    } = arguments;

    line.ask(
      GameDamageTableRead {
        creature,
        bone,
        power,
        armor_piercing,
      },
      |report| report.and_then(|report| GameReadReply::encode(&report)),
    )
  }
}
