//! The game's overlay: the one egui host over the view, showing the player's half (the HUD, inventory, search, main
//! menu and screens) and what the developer tools lend through `GameOverlayTools`, which names no tool.

pub(crate) mod game_overlay;
pub(crate) mod game_overlay_built;
pub(crate) mod game_overlay_content;
pub(crate) mod game_overlay_lent;
pub(crate) mod game_overlay_tools;
