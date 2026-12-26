//! Registration of the engine names of a run, and the collisions it refuses.

mod archive_pack_name_collision;
mod archive_pack_name_table;

pub(crate) use archive_pack_name_collision::ArchivePackNameCollision;
pub(crate) use archive_pack_name_table::ArchivePackNameTable;
