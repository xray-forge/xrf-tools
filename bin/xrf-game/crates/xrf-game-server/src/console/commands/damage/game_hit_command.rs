use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::damage::game_damage_table_read::GameDamageTableRead;

/// Arguments of `hit`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameHitArguments {
  /// Id of the living online creature, as `find` shows it
  pub(crate) creature: u64,
  /// Name of the damage type, as `damage table` lists them
  pub(crate) damage_type: String,
  /// Power of the hit, 1 by default
  #[argument(above = 0.0)]
  pub(crate) power: Option<f32>,
  /// Name of the bone the hit lands on, such as bip01_head; none by default
  pub(crate) bone: Option<String>,
  /// Piercing of the hit against armour, 0 by default
  #[argument(min = 0.0)]
  pub(crate) armor_piercing: Option<f32>,
  /// Id of the object that the hit counts as dealt by; the creature itself by default
  pub(crate) attacker: Option<u64>,
}

/// `hit <creature> <damage_type> [power] [bone] [armor_piercing] [attacker]`: hits a creature without a weapon. Goes
/// through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameHitCommand;

impl CommandDeclaration for GameHitCommand {
  const NAME: &'static str = "hit";
  const ABOUT: &'static str = "hits a creature without a weapon. The hit passes its armour, immunities, difficulty \
    and scripts as any other does, and may wound, wear and kill. `damage events` then tells what became of it, and \
    `damage table` what would without landing it";

  type Availability = Development;
  type Arguments = GameHitArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameHitCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameHitArguments) -> ConsoleReply {
    let GameHitArguments {
      creature,
      damage_type,
      power,
      bone,
      armor_piercing,
      attacker,
    } = arguments;
    let power: f32 = power.unwrap_or(GameDamageTableRead::POWER);
    let place: String = bone.as_ref().map(|bone| format!(" on {bone}")).unwrap_or_default();
    let reply: String = format!("Object {creature} takes a hit of {damage_type} of power {power}{place}");

    line.send(
      GameCommandKind::World(GameWorldCommand::Hit(xrf_game_state::GameHitCommand {
        creature,
        damage_type,
        power,
        armor_piercing: armor_piercing.unwrap_or_default(),
        bone,
        attacker,
      })),
      &reply,
    )
  }
}
