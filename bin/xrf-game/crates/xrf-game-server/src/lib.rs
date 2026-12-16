#![doc = include_str!("../README.md")]

pub(crate) mod read;
#[cfg(test)]
mod tests;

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
