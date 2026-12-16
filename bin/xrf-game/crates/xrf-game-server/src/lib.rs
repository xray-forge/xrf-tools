#![doc = include_str!("../README.md")]

pub(crate) mod console;
pub(crate) mod read;
pub(crate) mod save;
#[cfg(test)]
mod tests;

pub use crate::console::commands::alife::game_alife_command::GameAlifeCommand;
pub use crate::console::commands::alife::game_alife_events_command::{
  GameAlifeEventsArguments, GameAlifeEventsCommand,
};
pub use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
pub use crate::console::commands::alife::game_find_command::{GameFindArguments, GameFindCommand};
pub use crate::console::commands::alife::game_spawn_command::{GameSpawnArguments, GameSpawnCommand};
pub use crate::console::commands::inventory::game_inventory_command::{GameInventoryArguments, GameInventoryCommand};
pub use crate::console::commands::inventory::game_inventory_drop_command::{
  GameInventoryDropArguments, GameInventoryDropCommand,
};
pub use crate::console::commands::inventory::game_inventory_give_command::{
  GameInventoryGiveArguments, GameInventoryGiveCommand,
};
pub use crate::console::commands::inventory::game_inventory_move_command::{
  GameInventoryMoveArguments, GameInventoryMoveCommand,
};
pub use crate::console::commands::inventory::game_inventory_put_command::{
  GameInventoryPutArguments, GameInventoryPutCommand,
};
pub use crate::console::commands::inventory::game_inventory_quick_slot_command::{
  GameInventoryQuickSlotArguments, GameInventoryQuickSlotCommand,
};
pub use crate::console::commands::inventory::game_inventory_quick_use_command::{
  GameInventoryQuickUseArguments, GameInventoryQuickUseCommand,
};
pub use crate::console::commands::inventory::game_inventory_take_command::{
  GameInventoryTakeArguments, GameInventoryTakeCommand,
};
pub use crate::console::commands::inventory::game_inventory_use_command::{
  GameInventoryUseArguments, GameInventoryUseCommand,
};
pub use crate::console::commands::inventory::game_inventory_wield_command::{
  GameInventoryWieldArguments, GameInventoryWieldCommand,
};
pub use crate::console::commands::log::game_log_level::GameLogLevel;
pub use crate::console::commands::log::game_log_level_command::{GameLogLevelArguments, GameLogLevelCommand};
pub use crate::console::commands::movement::game_noclip_command::GameNoclipCommand;
pub use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
pub use crate::console::commands::pace::game_step_command::{GameStepArguments, GameStepCommand};
pub use crate::console::commands::patrol::game_patrol_list_command::{GamePatrolListArguments, GamePatrolListCommand};
pub use crate::console::commands::patrol::game_patrol_walk_command::{GamePatrolWalkArguments, GamePatrolWalkCommand};
pub use crate::console::commands::play::game_hooks_command::GameHooksCommand;
pub use crate::console::commands::play::game_quit_command::GameQuitCommand;
pub use crate::console::commands::play::game_start_command::{GameStartArguments, GameStartCommand};
pub use crate::console::commands::play::game_status_command::GameStatusCommand;
pub use crate::console::commands::play::game_stop_command::GameStopCommand;
pub use crate::console::commands::play::game_travel_command::{GameTravelArguments, GameTravelCommand};
pub use crate::console::commands::rules::game_rules_difficulty_command::{
  GameRulesDifficultyArguments, GameRulesDifficultyCommand,
};
pub use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
pub use crate::console::commands::save::game_save_command::{GameSaveArguments, GameSaveCommand};
pub use crate::console::commands::save::game_saves_command::GameSavesCommand;
pub use crate::console::commands::save::game_saves_delete_command::{GameSavesDeleteArguments, GameSavesDeleteCommand};
pub use crate::console::commands::state::game_state_check_command::GameStateCheckCommand;
pub use crate::console::commands::time::game_time_factor_command::{GameTimeFactorArguments, GameTimeFactorCommand};
pub use crate::console::commands::time::game_time_of_day_command::{GameTimeOfDayArguments, GameTimeOfDayCommand};
pub use crate::console::commands::weapon::game_attack_command::{GameAttackArguments, GameAttackCommand};
pub use crate::console::commands::weapon::game_weapon_aim_command::GameWeaponAimCommand;
pub use crate::console::commands::weapon::game_weapon_ammo_command::GameWeaponAmmoCommand;
pub use crate::console::commands::weapon::game_weapon_command::GameWeaponCommand;
pub use crate::console::commands::weapon::game_weapon_fire_command::GameWeaponFireCommand;
pub use crate::console::commands::weapon::game_weapon_lower_command::GameWeaponLowerCommand;
pub use crate::console::commands::weapon::game_weapon_mode_next_command::GameWeaponModeNextCommand;
pub use crate::console::commands::weapon::game_weapon_mode_prev_command::GameWeaponModePrevCommand;
pub use crate::console::commands::weapon::game_weapon_release_command::GameWeaponReleaseCommand;
pub use crate::console::commands::weapon::game_weapon_reload_command::GameWeaponReloadCommand;
pub use crate::console::game_server_commands::GameServerCommands;
pub use crate::console::game_server_effect::GameServerEffect;
pub use crate::console::game_server_family::GameServerFamily;
pub use crate::console::game_server_game::GameServerGame;
pub use crate::console::game_server_line::GameServerLine;
pub use crate::console::game_server_pace::GameServerPace;
pub use crate::read::alife::game_alife_lists::GameAlifeLists;
pub use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
pub use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;
pub use crate::read::alife::game_alife_read::GameAlifeRead;
pub use crate::read::alife::game_alife_reading::GameAlifeReading;
pub use crate::read::alife::game_alife_report::GameAlifeReport;
pub use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;
pub use crate::read::archive::game_state_check_read::GameStateCheckRead;
pub use crate::read::archive::game_state_check_report::GameStateCheckReport;
pub use crate::read::events::game_alife_event_kind_reading::GameAlifeEventKindReading;
pub use crate::read::events::game_alife_event_reading::GameAlifeEventReading;
pub use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
pub use crate::read::events::game_alife_history::GameAlifeHistory;
pub use crate::read::find::game_find_read::GameFindRead;
pub use crate::read::find::game_find_report::GameFindReport;
pub use crate::read::find::game_goto_object::GameGotoObject;
pub use crate::read::find::game_goto_read::GameGotoRead;
pub use crate::read::find::game_goto_report::GameGotoReport;
pub use crate::read::game_panel_read::GamePanelRead;
pub use crate::read::game_read::GameRead;
pub use crate::read::game_status_read::GameStatusRead;
pub use crate::read::game_time_of_day_read::GameTimeOfDayRead;
pub use crate::read::hooks::game_hooks_read::GameHooksRead;
pub use crate::read::inspect::game_inspect_object::GameInspectObject;
pub use crate::read::inspect::game_inspect_read::GameInspectRead;
pub use crate::read::inspect::game_inspect_reading::GameInspectReading;
pub use crate::read::inspect::game_inspect_target::GameInspectTarget;
pub use crate::read::inventory::game_inventory_read::GameInventoryRead;
pub use crate::read::inventory::game_inventory_report::GameInventoryReport;
pub use crate::read::movement::game_movement_reading::GameMovementReading;
pub use crate::read::patrol::game_patrol_list_read::GamePatrolListRead;
pub use crate::read::patrol::game_patrol_list_report::GamePatrolListReport;
pub use crate::read::weapon::game_weapon_read::GameWeaponRead;
pub use crate::read::weapon::game_weapon_report::GameWeaponReport;
pub use crate::save::game_load_answer::GameLoadAnswer;
pub use crate::save::game_load_ask::GameLoadAsk;
pub use crate::save::game_load_outcome::GameLoadOutcome;
pub use crate::save::game_save_answer::GameSaveAnswer;
pub use crate::save::game_save_ask::GameSaveAsk;
pub use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
pub use crate::save::game_save_delete_ask::GameSaveDeleteAsk;
pub use crate::save::game_save_listing::GameSaveListing;
pub use crate::save::game_save_loaded::GameSaveLoaded;
pub use crate::save::game_save_written::GameSaveWritten;
pub use crate::save::game_saves_listed::GameSavesListed;
