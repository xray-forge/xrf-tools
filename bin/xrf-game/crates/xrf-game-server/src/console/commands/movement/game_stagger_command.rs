use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// What `stagger` takes: the creature.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameStaggerArguments {
  /// The online creature's id, as find shows it
  pub(crate) creature: u64,
}

/// `stagger <creature>`: has a creature stagger as hits that wore it down do, through the loop, recorded and refused
/// during replays.
pub(crate) struct GameStaggerCommand;

impl CommandDeclaration for GameStaggerCommand {
  const NAME: &'static str = "stagger";
  const ABOUT: &'static str = "has an online creature stagger as from hits that wore it down, where its section names \
    how; the player never staggers";

  type Availability = Development;
  type Arguments = GameStaggerArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameStaggerCommand {
  fn run(line: &mut GameServerLine<'_>, GameStaggerArguments { creature }: GameStaggerArguments) -> ConsoleReply {
    line.send(
      GameCommand::World(GameWorldCommand::Stagger(creature)),
      &format!("Object {creature} is told to stagger"),
    )
  }
}
