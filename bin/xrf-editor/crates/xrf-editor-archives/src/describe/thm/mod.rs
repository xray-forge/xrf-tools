//! Description of a texture descriptor, with one file per `ThmFile` chunk.

mod archive_thm_bump;
mod archive_thm_description;
mod archive_thm_detail;
mod archive_thm_material;
mod file;
mod parameters;
mod texture;

pub(crate) use archive_thm_description::ArchiveThmDescription;
