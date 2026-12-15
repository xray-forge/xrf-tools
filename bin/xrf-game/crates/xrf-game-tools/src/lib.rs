#![doc = include_str!("../README.md")]

pub(crate) mod control;
pub(crate) mod devtools;
pub(crate) mod draw;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod game_tools;
pub(crate) mod memory;
pub(crate) mod overlay;
pub(crate) mod read;
pub(crate) mod screenshot;
#[cfg(test)]
mod tests;
pub(crate) mod timing;

pub use crate::control::game_control::GameControl;
pub use crate::control::game_wait_log::GameWaitLog;
pub use crate::devtools::commands::game_inspect_command::{GameInspectArguments, GameInspectCommand};
pub use crate::devtools::commands::game_panel_command::{GamePanelArguments, GamePanelCommand};
pub use crate::devtools::commands::game_tools_command::{GameToolsArguments, GameToolsCommand};
pub use crate::devtools::game_panels::GamePanels;
pub use crate::draw::commands::game_draw_command::{GameDrawArguments, GameDrawCommand};
pub use crate::draw::commands::game_view_debug_command::{GameViewDebugArguments, GameViewDebugCommand};
pub use crate::draw::game_debug_view::GameDebugView;
pub use crate::draw::game_draw_kind::GameDrawKind;
pub use crate::game_tools::GameTools;
pub use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
