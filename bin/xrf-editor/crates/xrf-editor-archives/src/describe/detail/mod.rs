//! Descriptions of detail objects: a standalone `.dm`, and the objects of a level's `level.details`, which use the same
//! record.

mod archive_detail_entry;
mod archive_detail_library_description;
mod archive_detail_model;

pub(crate) use archive_detail_library_description::ArchiveDetailLibraryDescription;
pub(crate) use archive_detail_model::ArchiveDetailModel;
