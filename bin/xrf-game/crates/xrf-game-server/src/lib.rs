#![doc = include_str!("../README.md")]

pub(crate) mod console;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod flow;
pub(crate) mod load;
pub(crate) mod read;
pub(crate) mod save;
#[cfg(test)]
mod tests;

pub use crate::console::commands::inventory::game_inventory_give_command::{
  GameInventoryGiveArguments, GameInventoryGiveCommand,
};
pub use crate::console::commands::movement::game_noclip_command::GameNoclipCommand;
pub use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
pub use crate::console::commands::pace::game_step_command::{GameStepArguments, GameStepCommand};
pub use crate::console::commands::play::game_quit_command::GameQuitCommand;
pub use crate::console::commands::play::game_start_command::{GameStartArguments, GameStartCommand};
pub use crate::console::commands::play::game_stop_command::GameStopCommand;
pub use crate::console::commands::rules::game_rules_difficulty_command::{
  GameRulesDifficultyArguments, GameRulesDifficultyCommand,
};
pub use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
pub use crate::console::commands::save::game_save_command::{GameSaveArguments, GameSaveCommand};
pub use crate::console::commands::save::game_saves_delete_command::{GameSavesDeleteArguments, GameSavesDeleteCommand};
pub use crate::console::commands::time::game_time_factor_command::{GameTimeFactorArguments, GameTimeFactorCommand};
pub use crate::console::commands::time::game_time_of_day_command::{GameTimeOfDayArguments, GameTimeOfDayCommand};
pub use crate::console::game_server_commands::GameServerCommands;
pub use crate::console::game_server_effect::GameServerEffect;
pub use crate::console::game_server_family::GameServerFamily;
pub use crate::console::game_server_game::GameServerGame;
pub use crate::console::game_server_line::GameServerLine;
pub use crate::console::game_server_pace::GameServerPace;
pub use crate::flow::game_flow_stage::GameFlowStage;
pub use crate::flow::game_server::GameServer;
pub use crate::flow::game_server_entered::GameServerEntered;
pub use crate::flow::game_server_notice::GameServerNotice;
pub use crate::flow::game_server_opened::GameServerOpened;
pub use crate::flow::game_simulation::GameSimulation;
pub use crate::load::game_load_id::GameLoadId;
pub use crate::load::game_load_parts::GameLoadParts;
pub use crate::load::game_load_progress::GameLoadProgress;
pub use crate::load::game_load_stage::GameLoadStage;
pub use crate::load::game_load_stage_state::GameLoadStageState;
pub use crate::load::opening::game_run_host::GameRunHost;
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
pub use crate::save::game_load_outcome::GameLoadOutcome;
pub use crate::save::game_save_answer::GameSaveAnswer;
pub use crate::save::game_save_delete_answer::GameSaveDeleteAnswer;
pub use crate::save::game_save_frame::GameSaveFrame;
pub use crate::save::game_save_listing::GameSaveListing;
pub use crate::save::game_save_loaded::GameSaveLoaded;
pub use crate::save::game_save_read::GameSaveRead;
pub use crate::save::game_save_restored::GameSaveRestored;
pub use crate::save::game_save_written::GameSaveWritten;
pub use crate::save::game_saves_listed::GameSavesListed;
pub use crate::save::game_server_saves::GameServerSaves;
