use serde::Serialize;
use xray_level::LevelSomFile;
use xrf_error::XrfResult;

use crate::describe::description::ArchiveBounds;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's sound occlusion mesh.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelSomDescription {
  pub version: u32,
  pub triangles: usize,
  /// Number of triangles that occlude from both sides, for each of which the loader adds a second, reversed face.
  pub two_sided: usize,
  /// Number of faces the sound renderer uses, reversed ones included.
  pub faces: usize,
  /// Smallest and largest share of sound a face lets through, absent for an empty mesh.
  pub minimum_occlusion: Option<f32>,
  pub maximum_occlusion: Option<f32>,
  /// Extent of the occluders, absent for an empty mesh.
  pub bounds: Option<ArchiveBounds>,
}

impl ArchiveLevelSomDescription {
  /// Reads the sound occlusion mesh of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a sound occlusion mesh.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelSomFile = LevelSomFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.version,
      triangles: file.polygons.len(),
      two_sided: file.get_two_sided_count(),
      faces: file.get_faces_count(),
      minimum_occlusion: file
        .polygons
        .iter()
        .map(|polygon| polygon.occlusion)
        .reduce(f32::min)
        .filter(|value| value.is_finite()),
      maximum_occlusion: file
        .polygons
        .iter()
        .map(|polygon| polygon.occlusion)
        .reduce(f32::max)
        .filter(|value| value.is_finite()),
      bounds: ArchiveBounds::of_points(file.polygons.iter().flat_map(|polygon| &polygon.vertices)),
    })
  }
}
