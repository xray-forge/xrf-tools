#![doc = include_str!("../README.md")]

pub(crate) mod clip;
pub(crate) mod definition;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;
pub(crate) mod hit_shape;
pub(crate) mod imported_model;
pub(crate) mod mesh;
pub(crate) mod model_place;
pub(crate) mod model_skeleton;
pub(crate) mod model_space;
pub(crate) mod tree;
pub(crate) mod xray_model_import;

#[cfg(test)]
mod tests;

pub use crate::clip::imported_clips::ImportedClips;
pub use crate::clip::xray_motion_import::XrayMotionImport;
pub use crate::definition::shared_rigs::SharedRigs;
pub use crate::definition::shared_sources::SharedSources;
pub use crate::imported_model::ImportedModel;
pub use crate::tree::model_import_finding::ModelImportFinding;
pub use crate::tree::model_import_report::ModelImportReport;
pub use crate::tree::model_source_file::ModelSourceFile;
pub use crate::tree::model_tree_import::ModelTreeImport;
pub use crate::tree::staged_model_import::StagedModelImport;
pub use crate::xray_model_import::XrayModelImport;
