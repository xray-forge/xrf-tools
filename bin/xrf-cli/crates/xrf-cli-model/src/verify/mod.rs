//! Check of glTF models after an edit.

pub(crate) mod check;
pub(crate) mod command;
pub(crate) mod definition_scope;
pub(crate) mod model_definition_file;
pub(crate) mod model_definitions;
pub(crate) mod model_rig;
pub(crate) mod model_rule;
pub(crate) mod model_verification;
pub(crate) mod model_verify_report;

#[cfg(test)]
mod tests;

pub(crate) use command::VerifyCommand;
