#![doc = include_str!("../README.md")]

pub(crate) mod console_answer;
pub(crate) mod console_argument;
pub(crate) mod console_call;
pub(crate) mod console_choice;
pub(crate) mod console_command;
pub(crate) mod console_command_info;
pub(crate) mod console_completion;
pub(crate) mod console_context;
pub(crate) mod console_declaration;
pub(crate) mod console_family;
pub(crate) mod console_help_arguments;
pub(crate) mod console_help_command;
pub(crate) mod console_line;
pub(crate) mod console_registry;
pub(crate) mod console_registry_completion;
pub(crate) mod console_registry_help;
pub(crate) mod console_reply;
pub(crate) mod console_value;
pub(crate) mod console_variable;
pub(crate) mod console_wraps;
pub(crate) mod pending;
#[cfg(test)]
mod tests;

pub use crate::console_answer::ConsoleAnswer;
pub use crate::console_argument::ConsoleArgument;
pub use crate::console_choice::ConsoleChoice;
pub use crate::console_command::ConsoleCommand;
pub use crate::console_command_info::ConsoleCommandInfo;
pub use crate::console_completion::ConsoleCompletion;
pub use crate::console_context::ConsoleContext;
pub use crate::console_declaration::ConsoleDeclaration;
pub use crate::console_family::ConsoleFamily;
pub use crate::console_help_arguments::ConsoleHelpArguments;
pub use crate::console_help_command::ConsoleHelpCommand;
pub use crate::console_line::ConsoleLine;
pub use crate::console_registry::ConsoleRegistry;
pub use crate::console_reply::ConsoleReply;
pub use crate::console_value::ConsoleValue;
pub use crate::console_variable::ConsoleVariable;
pub use crate::console_wraps::ConsoleWraps;
pub use crate::pending::Pending;
