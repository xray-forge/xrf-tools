use std::time::Instant;

use xray_level::{LevelCformFile, LevelCformGeometry};
use xrf_error::XrfResult;
use xrf_vfs::XraySearch;

use crate::level::LevelSource;
use crate::report::LevelReport;

/// Collision form of a level, `level.cform`, with the key of what was read.
pub struct LevelCollisionForm {
  /// `ContentKey` of the form as read (`LevelCformGeometry::hash_content`), which names data cached from it.
  pub key: [u8; 16],
  /// Vertices and faces of the form, each face with its material.
  pub geometry: LevelCformGeometry,
}

impl LevelCollisionForm {
  /// Reads the collision form of `source` through `search` and computes its key.
  ///
  /// # Errors
  ///
  /// Returns an error when the form cannot be read or parsed.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let bytes: Vec<u8> = source.read_file(search, LevelCformFile::FILE_NAME)?;
    let geometry: LevelCformGeometry = LevelCformFile::read_geometry_from_bytes(bytes)
      .map_err(|error| source.create_read_error(LevelCformFile::FILE_NAME, &error))?;
    let key: [u8; 16] = geometry.hash_content();

    LevelReport::collision_form(source, geometry.get_faces().len(), started);

    Ok(Self { key, geometry })
  }
}
