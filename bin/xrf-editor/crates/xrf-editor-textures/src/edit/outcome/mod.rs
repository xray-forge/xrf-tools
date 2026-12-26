//! Results of a save, a Save as, a build and a bump generation.

mod texture_build_omission_report;
mod texture_build_outcome;
mod texture_make_bump_outcome;
mod texture_save_as_outcome;
mod texture_save_outcome;

pub(crate) use texture_build_omission_report::TextureBuildOmissionReport;
pub(crate) use texture_build_outcome::TextureBuildOutcome;
pub(crate) use texture_make_bump_outcome::TextureMakeBumpOutcome;
pub(crate) use texture_save_as_outcome::TextureSaveAsOutcome;
pub(crate) use texture_save_outcome::TextureSaveOutcome;
