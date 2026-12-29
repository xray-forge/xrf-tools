//! New game from the tree's spawn: the spawn read in one pass, the start built from it, and the ladders, custom data
//! and supplies of its objects.

pub(crate) mod config;
pub(crate) mod creature_definition;
pub(crate) mod creature_kind;
pub(crate) mod entity;
pub(crate) mod game_creatures;
pub(crate) mod game_custom_data;
pub(crate) mod game_definitions;
pub(crate) mod game_ladders;
pub(crate) mod game_spawn;
pub(crate) mod game_spawn_start;
pub(crate) mod game_start;
pub(crate) mod game_start_characters;
pub(crate) mod game_start_parts;
pub(crate) mod game_supplies;
pub(crate) mod new_game;
pub(crate) mod placed_custom_data;
pub(crate) mod placement;
pub(crate) mod placement_parts;
pub(crate) mod story_object;
