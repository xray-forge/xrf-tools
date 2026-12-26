//! Subjects open in the explorer, with the commands that read and extract their files.

pub(crate) mod commands;
mod report;
mod request;
mod subject;
#[cfg(test)]
mod tests;

pub(crate) use report::{ArchiveOverrideReport, ArchiveResolution};
pub(crate) use request::ArchivesExtractRequest;
pub use subject::ArchiveSubjects;
pub(crate) use subject::{ArchiveNameIndex, ArchiveSubject, ArchiveWorld};
