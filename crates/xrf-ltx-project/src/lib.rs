#![doc = include_str!("../README.md")]

pub(crate) mod editing;
pub(crate) mod finding;
pub(crate) mod project;
pub(crate) mod schema;
pub(crate) mod source;

#[cfg(test)]
mod tests;

pub use crate::editing::LtxTreeEditor;
pub use crate::finding::{LtxFinding, LtxFindingKind};
pub use crate::project::{
  LtxEntryVerification, LtxFilesFormatter, LtxFormatOptions, LtxProject, LtxProjectFormatResult, LtxProjectOptions,
  LtxProjectVerifyResult, LtxReadCountersSnapshot, LtxRunPrinter, LtxVerifyEvent, LtxVerifyListener, LtxVerifyOptions,
};
pub use crate::schema::ltx_section_check::LtxSectionCheck;
pub use crate::schema::ltx_section_checker::LtxSectionChecker;
pub use crate::schema::ltx_section_issue::LtxSectionIssue;
pub use crate::schema::ltx_section_schema::LtxSectionSchema;
