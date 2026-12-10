//! What the generator gathers before it renders anything: the commands every plugin exported and the constants marked
//! for the bindings, with the types both carry.

mod collected_commands;
mod collected_constants;
mod command_parameter;
mod command_typescript;
mod specta_command;

pub(crate) use collected_commands::CollectedCommands;
pub(crate) use collected_constants::CollectedConstants;
pub(crate) use command_parameter::CommandParameter;
pub(crate) use command_typescript::CommandTypescript;
pub(crate) use specta_command::SpectaCommand;
