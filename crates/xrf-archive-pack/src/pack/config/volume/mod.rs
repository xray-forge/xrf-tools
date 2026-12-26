//! Settings of the volumes that a pack or a patch writes: payload mode, extension, header and size cap.

mod archive_pack_mode;
mod archive_volume_extension;
mod archive_volume_settings;

pub use archive_pack_mode::ArchivePackMode;
pub use archive_volume_extension::ArchiveVolumeExtension;
pub use archive_volume_settings::ArchiveVolumeSettings;
