//! Check of a game's sounds and their definitions.

pub(crate) mod command;
pub(crate) mod recording_check;
pub(crate) mod sound_check_rule;
pub(crate) mod sound_definition_check;
pub(crate) mod sound_definition_fault;
pub(crate) mod sound_tree;
pub(crate) mod sound_verification;
pub(crate) mod sound_verify_report;

#[cfg(test)]
mod tests;

pub(crate) use command::VerifyCommand;
