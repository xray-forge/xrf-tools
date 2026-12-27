#![doc = include_str!("../README.md")]

pub(crate) mod description;
pub(crate) mod game_attach;
pub(crate) mod launch;
pub(crate) mod line;

#[cfg(test)]
mod tests;

pub use crate::description::game_availability::GameAvailability;
pub use crate::description::game_console_command_description::GameConsoleCommandDescription;
pub use crate::description::game_console_description::GameConsoleDescription;
pub use crate::description::game_description::GameDescription;
pub use crate::description::game_description_digest::GameDescriptionDigest;
pub use crate::description::game_launch_description::GameLaunchDescription;
pub use crate::description::game_launch_option_description::GameLaunchOptionDescription;
pub use crate::description::game_launch_verb_description::GameLaunchVerbDescription;
pub use crate::description::game_read_description::GameReadDescription;
pub use crate::description::game_script_description::GameScriptDescription;
pub use crate::description::game_script_function_description::GameScriptFunctionDescription;
pub use crate::description::game_script_function_kind::GameScriptFunctionKind;
pub use crate::description::game_script_parameter_description::GameScriptParameterDescription;
pub use crate::description::game_script_side_description::GameScriptSideDescription;
pub use crate::description::game_script_subject::GameScriptSubject;
pub use crate::game_attach::GameAttach;
pub use crate::launch::game_launch::GameLaunch;
pub use crate::launch::game_launch_mode::GameLaunchMode;
pub use crate::launch::game_launch_window_input::GameLaunchWindowInput;
pub use crate::line::arguments::game_capture_mode::GameCaptureMode;
pub use crate::line::arguments::game_input::GameInput;
pub use crate::line::arguments::wait::game_wait_flow::GameWaitFlow;
pub use crate::line::arguments::wait::game_wait_request::GameWaitRequest;
pub use crate::line::arguments::wait::game_wait_until::GameWaitUntil;
pub use crate::line::game_console_result::GameConsoleResult;
pub use crate::line::game_describe_result::GameDescribeResult;
pub use crate::line::game_error_code::GameErrorCode;
pub use crate::line::game_event::GameEvent;
pub use crate::line::game_line::GameLine;
pub use crate::line::game_request::GameRequest;
pub use crate::line::game_request_kind::GameRequestKind;
pub use crate::line::game_response::GameResponse;
