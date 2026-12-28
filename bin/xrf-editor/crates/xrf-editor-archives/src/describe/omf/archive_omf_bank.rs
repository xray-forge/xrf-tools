use serde::Serialize;
use xray_skeleton::{SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionFlag};

use crate::describe::omf::archive_omf_motion::ArchiveOmfMotion;

/// Totals of a motion bank.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOmfBank {
  pub version: u16,
  /// Whether the version stores motion marks, which version 3 does not.
  pub carries_marks: bool,
  pub motions: usize,
  /// Number of motions flagged `esmFX`, which play on a bone rather than on a part.
  pub effects: usize,
  pub bones: usize,
  pub frames: u32,
  /// Total duration of the motions in seconds, at the format's fixed frame rate and without playback speed.
  pub duration_seconds: f32,
  /// Number of motions whose payload has another name than the motion.
  pub diverging_labels: usize,
  /// Number of motions with at least one mark.
  pub marked_motions: usize,
  /// Number of motions whose declared falloff the engine replaces on load.
  pub replaced_falloffs: usize,
}

impl ArchiveOmfBank {
  /// Sums up a bank from its described motions.
  pub fn of(bank: &SkeletonMotionBank, motions: &[ArchiveOmfMotion]) -> Self {
    let frames: u32 = motions.iter().map(|motion| motion.frames).sum();

    Self {
      version: bank.version,
      carries_marks: bank.version >= SkeletonMotionDefinition::MARKS_VERSION,
      motions: motions.len(),
      // Counted by the flag, because twelve vanilla effects target no bone and their described target does not show
      // that they are effects.
      effects: bank
        .motions
        .iter()
        .filter(|motion| SkeletonMotionFlag::Fx.is_set_in(motion.definition.flags))
        .count(),
      bones: bank.get_bones_count(),
      frames,
      duration_seconds: ArchiveOmfMotion::get_duration_seconds(frames),
      diverging_labels: motions.iter().filter(|motion| motion.has_diverging_label).count(),
      marked_motions: motions.iter().filter(|motion| !motion.marks.is_empty()).count(),
      replaced_falloffs: motions.iter().filter(|motion| motion.blend.is_falloff_replaced).count(),
    }
  }
}
