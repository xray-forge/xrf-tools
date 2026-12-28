//! Commands, groups and arguments as the reference describes them, read from their clap definitions.

mod argument_reference;
mod argument_value_reference;
mod command_reference;
mod group_reference;
mod required_choice_reference;

pub(super) use argument_reference::ArgumentReference;
pub(super) use command_reference::CommandReference;
pub(super) use group_reference::GroupReference;
pub(super) use required_choice_reference::RequiredChoiceReference;
