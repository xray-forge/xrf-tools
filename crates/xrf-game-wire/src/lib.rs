#![doc = include_str!("../README.md")]

pub(crate) mod command;
pub(crate) mod exposed;
pub(crate) mod game_attach;
pub(crate) mod launch;
pub(crate) mod line;

#[cfg(test)]
mod tests;

// The derive's expansion names `::xrf_game_wire`, which this crate's exposed commands and tests derive under too.
extern crate self as xrf_game_wire;

pub use xrf_game_wire_derive::{CommandAnswer, CommandArguments};

pub use crate::command::answer::command_answer::CommandAnswer;
pub use crate::command::answer::command_answer_field::CommandAnswerField;
pub use crate::command::answer::command_answer_kind::CommandAnswerKind;
pub use crate::command::answer::command_answering::CommandAnswering;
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
