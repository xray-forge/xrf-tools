//! The tools' halves of the game's overlay, lent to it through `GameOverlayTools`: the console's
//! (`GameConsoleOverlay`: the drawer and the tools' keys), every run's, and in a development run the developer tools'
//! (`GameToolsOverlay`), which adds the readouts, the open panels, the menu bar and the tools' drawings over it.

pub(crate) mod game_console_overlay;
pub(crate) mod game_tools_content;
pub(crate) mod game_tools_drawer;
pub(crate) mod game_tools_overlay;
pub(crate) mod game_tools_taken;
