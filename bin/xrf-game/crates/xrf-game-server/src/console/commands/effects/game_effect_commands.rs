use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::effects::game_attribute_set_command::GameAttributeSetCommand;
use crate::console::commands::effects::game_effect_apply_command::GameEffectApplyCommand;
use crate::console::commands::effects::game_effect_clear_command::GameEffectClearCommand;
use crate::console::commands::effects::game_effect_events_command::GameEffectEventsCommand;
use crate::console::commands::effects::game_effect_remove_command::GameEffectRemoveCommand;
use crate::console::commands::effects::game_effect_status_command::GameEffectStatusCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Console commands for the effects on creatures and their attributes, the player's unless a creature's id is given.
/// Changes go through the loop, so they are recorded, and refused during replays.
pub(crate) struct GameEffectCommands;

impl GameEffectCommands {
  /// Name of the attributes command group.
  pub(crate) const ATTRIBUTES: &'static str = "attributes";
  /// Name of the effects command group.
  pub(crate) const EFFECTS: &'static str = "effects";

  /// Registers effects and attributes commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameEffectApplyCommand>());
    registry.register(ConsoleCommand::of::<GameEffectRemoveCommand>());
    registry.register(ConsoleCommand::of::<GameEffectClearCommand>());
    registry.register(ConsoleCommand::of::<GameEffectStatusCommand>());
    registry.register(ConsoleCommand::of::<GameEffectEventsCommand>());
    registry.register(ConsoleCommand::of::<GameAttributeSetCommand>());
  }

  /// Sends the command that `make` makes for `creature`, the player unless given, and answers once a tick takes it.
  /// `make` returns the command and what its answer says of the creature.
  pub(crate) fn send(
    line: &mut GameServerLine<'_>,
    creature: Option<u64>,
    make: impl FnOnce(u64) -> (GameWorldCommand, String),
  ) -> ConsoleReply {
    let Some(creature) = creature.or_else(|| line.find_player()) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_PLAYER));
    };
    let (command, told): (GameWorldCommand, String) = make(creature);

    line.send(GameCommandKind::World(command), &format!("Object {creature} {told}"))
  }
}
