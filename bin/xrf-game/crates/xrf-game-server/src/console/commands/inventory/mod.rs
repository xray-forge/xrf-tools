//! The inventory group, `inventory` listing what an owner holds and its verbs giving, taking, putting, dropping, using,
//! moving and wielding items and naming and using quick slots, declared, and its registrar.

pub(crate) mod game_inventory_command;
pub(crate) mod game_inventory_commands;
pub(crate) mod game_inventory_drop_active_command;
pub(crate) mod game_inventory_drop_command;
pub(crate) mod game_inventory_give_command;
pub(crate) mod game_inventory_move_command;
pub(crate) mod game_inventory_put_command;
pub(crate) mod game_inventory_quick_slot_command;
pub(crate) mod game_inventory_quick_use_command;
pub(crate) mod game_inventory_take_all_command;
pub(crate) mod game_inventory_take_command;
pub(crate) mod game_inventory_use_command;
pub(crate) mod game_inventory_wield_command;
