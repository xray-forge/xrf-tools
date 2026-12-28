#![doc = include_str!("../README.md")]

pub(crate) mod console;
pub(crate) mod control;
pub(crate) mod crash;
pub(crate) mod devtools;
pub(crate) mod draw;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod game_tools;
pub(crate) mod game_tools_state;
pub(crate) mod memory;
pub(crate) mod overlay;
pub(crate) mod read;
pub(crate) mod screenshot;
#[cfg(test)]
mod tests;
pub(crate) mod timing;

pub use crate::control::game_control_layer::GameControlLayer;
pub use crate::control::game_wait_log::GameWaitLog;
pub use crate::game_tools::GameTools;
pub use crate::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
