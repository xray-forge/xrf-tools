use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::effects::game_effect_events_command::GameEffectEventsCommand;
use crate::console::commands::effects::game_effect_status_command::GameEffectStatusCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands that read the effects on creatures, the player's unless a creature's id is given.
pub(crate) struct GameEffectCommands;

impl GameEffectCommands {
  /// Name of the effects command group.
  pub(crate) const EFFECTS: &'static str = "effects";

  /// Registers effects commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameEffectStatusCommand>());
    registry.register(ConsoleCommand::of::<GameEffectEventsCommand>());
  }
}
