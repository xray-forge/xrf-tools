#![doc = include_str!("../README.md")]

pub(crate) mod command;
pub(crate) mod game_attach;
pub(crate) mod launch;
pub(crate) mod line;

#[cfg(test)]
mod tests;

// The derive's expansion names `::xrf_game_wire`, which this crate's own tests derive under too.
#[cfg(test)]
extern crate self as xrf_game_wire;

pub use xrf_game_wire_derive::CommandArguments;

pub use crate::command::command_argument::command_argument::CommandArgument;
pub use crate::command::command_arguments::CommandArguments;
pub use crate::command::command_availability::CommandAvailability;
pub use crate::command::command_declaration::CommandDeclaration;
pub use crate::command::command_kind::CommandKind;
pub use crate::command::command_no_arguments::CommandNoArguments;
pub use crate::command::command_presence::CommandPresence;
pub use crate::command::command_real_bounds::CommandRealBounds;
pub use crate::command::command_real_end::CommandRealEnd;
pub use crate::command::command_signature::CommandSignature;
pub use crate::command::values::command_refusal::CommandRefusal;
pub use crate::command::values::command_values::CommandValues;
pub use crate::game_attach::GameAttach;
pub use crate::launch::game_launch::GameLaunch;
pub use crate::launch::game_launch_mode::GameLaunchMode;
pub use crate::launch::game_launch_options::GameLaunchOptions;
pub use crate::launch::game_launch_window_input::GameLaunchWindowInput;
pub use crate::line::arguments::game_capture_mode::GameCaptureMode;
pub use crate::line::arguments::game_input::GameInput;
pub use crate::line::arguments::game_pose_camera::GamePoseCamera;
pub use crate::line::arguments::read::game_frame_section::GameFrameSection;
pub use crate::line::arguments::read::game_read_subject::GameReadSubject;
pub use crate::line::arguments::wait::game_wait_flow::GameWaitFlow;
pub use crate::line::arguments::wait::game_wait_request::GameWaitRequest;
pub use crate::line::arguments::wait::game_wait_until::GameWaitUntil;
pub use crate::line::game_event::GameEvent;
pub use crate::line::game_line::GameLine;
pub use crate::line::game_request::GameRequest;
pub use crate::line::game_request_kind::GameRequestKind;
pub use crate::line::game_response::GameResponse;
