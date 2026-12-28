use serde::Serialize;
use xray_level::LevelLightsFile;
use xrf_error::XrfResult;

use crate::describe::description::ArchiveBounds;
use crate::describe::level::lights::ArchiveLevelLightsGroup;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's compiled lights.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelLightsDescription {
  pub lights: usize,
  /// Number of lights the runtime turns into light sources: the point lights of the chunk it reads.
  pub used: usize,
  /// Every chunk of the file, including those that hold no lights.
  pub groups: Vec<ArchiveLevelLightsGroup>,
  /// Extent of the light positions, absent for a file without lights.
  pub bounds: Option<ArchiveBounds>,
}

impl ArchiveLevelLightsDescription {
  /// Reads the compiled lights of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a light list.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelLightsFile = LevelLightsFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      lights: file.get_lights_count(),
      used: file.get_hemi_lights().count(),
      bounds: ArchiveBounds::of_points(file.iter_lights().map(|light| &light.position)),
      groups: ArchiveLevelLightsGroup::of_all(&file.chunks),
    })
  }
}
