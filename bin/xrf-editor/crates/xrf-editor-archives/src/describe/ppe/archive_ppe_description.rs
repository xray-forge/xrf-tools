use serde::Serialize;
use xray_ppe::PpeFile;
use xrf_error::XrfResult;

use crate::describe::animation::ArchiveAnimationChannel;
use crate::describe::ppe::archive_ppe_color::ArchivePpeColor;
use crate::describe::ppe::archive_ppe_color_map::ArchivePpeColorMap;
use crate::describe::source::ArchiveDescribeSource;

/// Description of one post-process effect.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePpeDescription {
  pub version: u32,
  /// Duration of the effect in seconds: the longest span of a parameter, not the time of the last key.
  pub length_seconds: f32,
  /// Number of keys in all parameters.
  pub keys: usize,
  /// Three colour parameters, in file order.
  pub colors: Vec<ArchivePpeColor>,
  /// Seven scalar parameters, in file order.
  pub values: Vec<ArchiveAnimationChannel>,
  /// Colour grading, absent below version 2.
  pub color_map: Option<ArchivePpeColorMap>,
}

impl ArchivePpeDescription {
  /// Reads the post-process effect of an entry and resolves its gradient texture.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read, has an unsupported version, or does not hold the fixed set of
  /// parameters.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: PpeFile = PpeFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.get_version(),
      length_seconds: file.get_length_seconds(),
      keys: file.get_keys_count(),
      colors: ArchivePpeColor::of_all(file.get_colors()),
      values: ArchiveAnimationChannel::of_all(file.get_values()),
      color_map: file
        .color_map
        .as_ref()
        .map(|color_map| ArchivePpeColorMap::of(source, color_map)),
    })
  }
}
