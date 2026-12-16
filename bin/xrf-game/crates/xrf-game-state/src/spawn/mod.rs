//! A new game as the tree's spawn places it: the spawn read in one pass, the start it gives, and what objects take from
//! it (ladders, custom data, supplies), indexed by spawn id; and the firearms it runs.

pub(crate) mod game_custom_data;
pub(crate) mod game_ladders;
pub(crate) mod game_spawn;
pub(crate) mod game_spawn_start;
pub(crate) mod game_start;
pub(crate) mod game_supplies;
pub(crate) mod game_weapon_configs;
pub(crate) mod spawn_id_index;
pub(crate) mod spawned_custom_data;
