#![doc = include_str!("../README.md")]

pub(crate) mod answer;
pub(crate) mod availability;
pub(crate) mod command_argument;
pub(crate) mod command_arguments;
pub(crate) mod command_declaration;
pub(crate) mod command_exposure;
pub(crate) mod command_kind;
pub(crate) mod command_no_arguments;
pub(crate) mod command_presence;
pub(crate) mod command_real_bounds;
pub(crate) mod command_real_end;
pub(crate) mod command_signature;
pub(crate) mod serde_variants;
pub(crate) mod values;

#[cfg(test)]
mod tests;

// The derive's expansion names `::xrf_game_command`, which this crate's tests derive under too.
extern crate self as xrf_game_command;

pub use xrf_game_command_derive::{CommandAnswer, CommandArguments};

pub use crate::answer::command_answer::CommandAnswer;
pub use crate::answer::command_answer_field::CommandAnswerField;
pub use crate::answer::command_answer_kind::CommandAnswerKind;
pub use crate::answer::command_answering::CommandAnswering;
pub use crate::availability::command_availability::CommandAvailability;
pub use crate::availability::command_availability_marker::CommandAvailabilityMarker;
pub use crate::availability::development::Development;
pub use crate::availability::release::Release;
pub use crate::command_argument::command_argument::CommandArgument;
pub use crate::command_arguments::CommandArguments;
pub use crate::command_declaration::CommandDeclaration;
pub use crate::command_exposure::CommandExposure;
pub use crate::command_kind::CommandKind;
pub use crate::command_no_arguments::CommandNoArguments;
pub use crate::command_presence::CommandPresence;
pub use crate::command_real_bounds::CommandRealBounds;
pub use crate::command_real_end::CommandRealEnd;
pub use crate::command_signature::CommandSignature;
pub use crate::values::command_refusal::CommandRefusal;
pub use crate::values::command_values::CommandValues;
