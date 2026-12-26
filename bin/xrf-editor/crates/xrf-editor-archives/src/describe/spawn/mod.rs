//! Descriptions of the two `.spawn` formats: a game spawn and a level's object list.

mod archive_level_spawn_description;
mod archive_level_spawn_section;
mod archive_spawn_description;
mod archive_spawn_section;

pub(crate) use archive_level_spawn_description::ArchiveLevelSpawnDescription;
pub(crate) use archive_spawn_description::ArchiveSpawnDescription;
