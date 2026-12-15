#![doc = include_str!("../README.md")]

pub(crate) mod description;
pub(crate) mod exposed;
pub(crate) mod game_attach;
pub(crate) mod launch;
pub(crate) mod line;

#[cfg(test)]
mod tests;

pub use crate::description::game_console_command_description::GameConsoleCommandDescription;
pub use crate::description::game_console_description::GameConsoleDescription;
pub use crate::description::game_description::GameDescription;
pub use crate::description::game_description_digest::GameDescriptionDigest;
pub use crate::description::game_launch_description::GameLaunchDescription;
pub use crate::description::game_launch_option_description::GameLaunchOptionDescription;
pub use crate::exposed::game_camera_pose_command::{
  GameCameraPoseAnswer, GameCameraPoseArguments, GameCameraPoseCommand,
};
pub use crate::exposed::game_exposed_command::GameExposedCommand;
pub use crate::exposed::game_exposed_commands::GameExposedCommands;
pub use crate::game_attach::GameAttach;
pub use crate::launch::game_launch::GameLaunch;
pub use crate::launch::game_launch_mode::GameLaunchMode;
pub use crate::launch::game_launch_options::GameLaunchOptions;
pub use crate::launch::game_launch_window_input::GameLaunchWindowInput;
pub use crate::line::arguments::game_capture_mode::GameCaptureMode;
pub use crate::line::arguments::game_input::GameInput;
pub use crate::line::arguments::read::game_frame_section::GameFrameSection;
pub use crate::line::arguments::read::game_read_subject::GameReadSubject;
pub use crate::line::arguments::wait::game_wait_flow::GameWaitFlow;
pub use crate::line::arguments::wait::game_wait_request::GameWaitRequest;
pub use crate::line::arguments::wait::game_wait_until::GameWaitUntil;
pub use crate::line::game_console_result::GameConsoleResult;
pub use crate::line::game_event::GameEvent;
pub use crate::line::game_line::GameLine;
pub use crate::line::game_request::GameRequest;
pub use crate::line::game_request_kind::GameRequestKind;
pub use crate::line::game_response::GameResponse;
