//! Edits a visual in place: every chunk but the changed one is copied as it was.

pub(crate) mod ogf_motion_refs_processor;
pub(crate) mod ogf_raw_patch;
pub(crate) mod ogf_refs_patch_report;
pub(crate) mod ogf_texture_refs_processor;
pub(crate) mod ogf_texture_rename;

pub use ogf_motion_refs_processor::OgfMotionRefsProcessor;
pub use ogf_refs_patch_report::OgfRefsPatchReport;
pub use ogf_texture_refs_processor::OgfTextureRefsProcessor;
