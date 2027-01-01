use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::relations::game_relation_faction_command::GameRelationFactionCommand;
use crate::console::commands::relations::game_relation_object_command::GameRelationObjectCommand;
use crate::console::commands::relations::game_relation_species_command::GameRelationSpeciesCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands that read who is friend or foe.
pub(crate) struct GameRelationCommands;

impl GameRelationCommands {
  /// Name of the relations command group.
  pub(crate) const RELATIONS: &'static str = "relations";

  /// Registers relations commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameRelationFactionCommand>());
    registry.register(ConsoleCommand::of::<GameRelationSpeciesCommand>());
    registry.register(ConsoleCommand::of::<GameRelationObjectCommand>());
  }
}
