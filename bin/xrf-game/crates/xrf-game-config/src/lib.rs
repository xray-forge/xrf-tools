#![doc = include_str!("../README.md")]

pub(crate) mod file;
pub(crate) mod issue;
pub(crate) mod read;

#[cfg(test)]
mod tests;

// A condlist is a value a config holds, read here and judged by the systems that read it.
pub use xrf_ltx::{Condlist, CondlistBranch, CondlistCondition};
// An issue's severity is the one every XRF report gives its findings.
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
