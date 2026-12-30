pub(crate) mod command;
pub(crate) mod definition_report;
pub(crate) mod definition_verification;
pub(crate) mod report;

#[cfg(test)]
mod tests;

pub(crate) use command::VerifyCommand;
