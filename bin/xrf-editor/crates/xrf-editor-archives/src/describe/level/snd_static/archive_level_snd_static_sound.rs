use serde::Serialize;
use xray_level::LevelSndStaticSound;
use xrf_vfs::XrayAssetType;

use crate::describe::description::ArchiveReference;
use crate::describe::source::ArchiveDescribeSource;

/// One sound placed on a level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelSndStaticSound {
  /// Sound file, absent when the record names none.
  pub sound: Option<ArchiveReference>,
  pub volume: f32,
  pub frequency: f32,
  /// Whether the sound plays only at certain hours of the day, as four of the 670 shipped ones do. Two zero bounds mean
  /// no limit.
  pub is_scheduled: bool,
  pub active_from: u32,
  pub active_to: u32,
}

impl ArchiveLevelSndStaticSound {
  /// Describes every sound placed on a level and resolves its file.
  pub fn of_all(source: &ArchiveDescribeSource<'_>, sounds: &[LevelSndStaticSound]) -> Vec<Self> {
    sounds.iter().map(|sound| Self::of(source, sound)).collect()
  }

  /// Describes one placed sound.
  fn of(source: &ArchiveDescribeSource<'_>, sound: &LevelSndStaticSound) -> Self {
    Self {
      sound: (!sound.sound.is_empty()).then(|| ArchiveReference::resolve(source, XrayAssetType::Ogg, &sound.sound)),
      volume: sound.volume,
      frequency: sound.frequency,
      is_scheduled: sound.active.is_bounded(),
      active_from: sound.active.from,
      active_to: sound.active.to,
    }
  }
}
