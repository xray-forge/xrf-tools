use std::time::Instant;

use xrf_error::XrfResult;
use xrf_hash::ContentKey;
use xrf_level::{LevelCformFile, LevelCformGeometry};
use xrf_vfs::XraySearch;

use crate::level::LevelSource;
use crate::report::LevelReport;

/// A level's collision form, `level.cform`, as the readers deriving from it share it: its geometry, and the key of its
/// bytes that caches name what they derive from it by.
pub struct LevelCollisionForm {
  /// The [`ContentKey`] of the form's bytes.
  pub key: [u8; 16],
  /// The form's vertices and faces, each face with its material.
  pub geometry: LevelCformGeometry,
}

impl LevelCollisionForm {
  /// Reads the collision form of `source` through `search`, keying its bytes as it parses them.
  ///
  /// # Errors
  ///
  /// Returns an error when the form cannot be read or parsed.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let bytes: Vec<u8> = source.read_file(search, LevelCformFile::FILE_NAME)?;
    let key: [u8; 16] = ContentKey::of(&bytes);
    let geometry: LevelCformGeometry = LevelCformFile::read_geometry_from_bytes(bytes)
      .map_err(|error| source.create_read_error(LevelCformFile::FILE_NAME, &error))?;

    LevelReport::collision_form(source, geometry.get_faces().len(), started);

    Ok(Self { key, geometry })
  }
}
