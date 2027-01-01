use xrf_game_console::ConsoleRegistry;

use crate::console::commands::action::game_action_commands::GameActionCommands;
use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::commands::damage::game_damage_commands::GameDamageCommands;
use crate::console::commands::effects::game_effect_commands::GameEffectCommands;
use crate::console::commands::facts::game_fact_commands::GameFactCommands;
use crate::console::commands::inventory::game_inventory_commands::GameInventoryCommands;
use crate::console::commands::log::game_log_commands::GameLogCommands;
use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::commands::movement::game_movement_commands::GameMovementCommands;
use crate::console::commands::pace::game_pace_commands::GamePaceCommands;
use crate::console::commands::patrol::game_patrol_commands::GamePatrolCommands;
use crate::console::commands::play::game_play_commands::GamePlayCommands;
use crate::console::commands::relations::game_relation_commands::GameRelationCommands;
use crate::console::commands::rules::game_rules_commands::GameRulesCommands;
use crate::console::commands::save::game_save_commands::GameSaveCommands;
use crate::console::commands::state::game_state_commands::GameStateCommands;
use crate::console::commands::time::game_time_commands::GameTimeCommands;
use crate::console::commands::weapon::game_weapon_commands::GameWeaponCommands;
use crate::console::game_server_family::GameServerFamily;

/// Console commands of the server, one registrar per system.
pub struct GameServerCommands;

impl GameServerCommands {
  /// Creates the registry of the server's commands.
  pub fn create() -> ConsoleRegistry<GameServerFamily> {
    let mut registry: ConsoleRegistry<GameServerFamily> = ConsoleRegistry::default();

    GamePlayCommands::register(&mut registry);
    GameRulesCommands::register(&mut registry);
    GameFactCommands::register(&mut registry);
    GameLogicCommands::register(&mut registry);
    GameRelationCommands::register(&mut registry);
    GameSaveCommands::register(&mut registry);
    GameTimeCommands::register(&mut registry);
    GamePaceCommands::register(&mut registry);
    GameStateCommands::register(&mut registry);
    GameLogCommands::register(&mut registry);
    GameActionCommands::register(&mut registry);
    GameMovementCommands::register(&mut registry);
    GameAlifeCommands::register(&mut registry);
    GamePatrolCommands::register(&mut registry);
    GameInventoryCommands::register(&mut registry);
    GameEffectCommands::register(&mut registry);
    GameDamageCommands::register(&mut registry);
    GameWeaponCommands::register(&mut registry);

    registry
  }
}
