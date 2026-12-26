#![doc = include_str!("../README.md")]

pub(crate) mod file;
pub(crate) mod issue;
pub(crate) mod read;

#[cfg(test)]
mod tests;

// Condlists are config values, read here and evaluated by the systems that use them.
pub use xrf_ltx::{Condlist, CondlistBranch, CondlistCondition};
// Severity shared with every XRF report.
pub use xrf_report::Severity;

pub use crate::file::config_file::ConfigFile;
pub use crate::file::config_source::ConfigSource;
pub use crate::file::section_definition_check::SectionDefinitionCheck;
pub use crate::file::section_names::SectionNames;
pub use crate::issue::config_issue::ConfigIssue;
pub use crate::issue::config_issue_log::ConfigIssueLog;
pub use crate::issue::config_issues::ConfigIssues;
pub use crate::read::config_reader::ConfigReader;
pub use crate::read::config_value::ConfigValue;
