use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::logic::game_logic_emit_event_command::GameLogicEmitEventCommand;
use crate::console::commands::logic::game_logic_enter_state_command::GameLogicEnterStateCommand;
use crate::console::commands::logic::game_logic_events_command::GameLogicEventsCommand;
use crate::console::commands::logic::game_logic_rule_command::GameLogicRuleCommand;
use crate::console::commands::logic::game_logic_rules_command::GameLogicRulesCommand;
use crate::console::commands::logic::game_logic_state_machine_command::GameLogicStateMachineCommand;
use crate::console::commands::logic::game_logic_state_machines_command::GameLogicStateMachinesCommand;
use crate::console::commands::logic::game_logic_stats_command::GameLogicStatsCommand;
use crate::console::commands::logic::game_logic_trace_command::GameLogicTraceCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands that show the world's logic at work, and move it by hand.
pub(crate) struct GameLogicCommands;

impl GameLogicCommands {
  /// Name of the logic command group. `rules` lists the rules of the game, such as its difficulty.
  pub(crate) const LOGIC: &'static str = "logic";

  /// Registers logic commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameLogicRulesCommand>());
    registry.register(ConsoleCommand::of::<GameLogicRuleCommand>());
    registry.register(ConsoleCommand::of::<GameLogicStateMachinesCommand>());
    registry.register(ConsoleCommand::of::<GameLogicStateMachineCommand>());
    registry.register(ConsoleCommand::of::<GameLogicEnterStateCommand>());
    registry.register(ConsoleCommand::of::<GameLogicEventsCommand>());
    registry.register(ConsoleCommand::of::<GameLogicEmitEventCommand>());
    registry.register(ConsoleCommand::of::<GameLogicTraceCommand>());
    registry.register(ConsoleCommand::of::<GameLogicStatsCommand>());
  }
}
