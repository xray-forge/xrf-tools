//! Contract of every command: its input and arguments, its run context, its failures and its domain group.

mod command_category;
mod command_context;
mod command_error;
mod command_example;
mod command_group;
mod command_input;
#[cfg(any(test, feature = "testing"))]
pub mod command_testing;
mod generic_command;

pub use command_category::CommandCategory;
pub use command_context::CommandContext;
pub use command_error::{CommandError, CommandResult};
pub use command_example::CommandExample;
pub use command_group::CommandGroup;
pub use command_input::CommandInput;
pub use generic_command::GenericCommand;
