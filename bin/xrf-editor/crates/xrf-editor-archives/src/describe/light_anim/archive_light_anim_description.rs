use serde::Serialize;
use xray_light_anim::LightAnimFile;
use xrf_error::XrfResult;

use crate::describe::light_anim::archive_light_anim_item::ArchiveLightAnimItem;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the colour animation library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLightAnimDescription {
  pub version: u16,
  /// Whether the colours are stored with red and blue swapped, which the engine corrects on load.
  pub is_bgr: bool,
  pub items: Vec<ArchiveLightAnimItem>,
  /// Number of keys in all animations.
  pub keys: usize,
}

impl ArchiveLightAnimDescription {
  /// Reads the colour animation library of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a colour animation library.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LightAnimFile = LightAnimFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.version,
      is_bgr: file.is_bgr(),
      keys: file.get_keys_count(),
      items: ArchiveLightAnimItem::of_all(&file.items),
    })
  }
}
