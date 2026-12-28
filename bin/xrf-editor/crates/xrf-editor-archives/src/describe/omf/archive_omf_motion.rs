use serde::Serialize;
use xray_skeleton::{SkeletonMotion, SkeletonMotionFlag, SkeletonMotionPayload, SkeletonPart};

use crate::describe::omf::archive_omf_blend::ArchiveOmfBlend;
use crate::describe::omf::archive_omf_mark::ArchiveOmfMark;
use crate::describe::omf::archive_omf_quantized::ArchiveOmfQuantized;
use crate::describe::omf::archive_omf_target::ArchiveOmfTarget;

/// One motion of a bank.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOmfMotion {
  /// Name the engine finds the motion by. It comes from the definition, not from the payload's label.
  pub name: String,
  pub frames: u32,
  /// Duration in seconds at the format's fixed 30 fps, without playback speed.
  pub duration_seconds: f32,
  /// Duration in seconds at the playback speed, or `None` when the engine reads a speed of zero.
  pub playback_seconds: Option<f32>,
  pub speed: ArchiveOmfQuantized,
  pub power: ArchiveOmfQuantized,
  pub blend: ArchiveOmfBlend,
  pub target: ArchiveOmfTarget,
  /// Names of the set flags, in bit order.
  pub flags: Vec<String>,
  /// Bits of the flag word without a known name.
  pub unnamed_flags: u32,
  pub marks: Vec<ArchiveOmfMark>,
  /// Whether the payload's label differs from the motion's name.
  pub has_diverging_label: bool,
}

impl ArchiveOmfMotion {
  /// Describes one motion, with its target named from the bank's `parts`.
  pub fn of(motion: &SkeletonMotion, parts: &[SkeletonPart]) -> Self {
    let definition = &motion.definition;
    let is_fx: bool = SkeletonMotionFlag::Fx.is_set_in(definition.flags);
    let speed: ArchiveOmfQuantized = ArchiveOmfQuantized::of(definition.speed);
    let duration_seconds: f32 = motion.payload.get_duration_seconds();

    Self {
      name: definition.name.clone(),
      frames: motion.payload.count,
      duration_seconds,
      // `CKinematicsAnimated::LL_MotionTime` divides by the speed, so a motion of speed zero has no playback time.
      playback_seconds: (speed.value > 0.0).then_some(duration_seconds / speed.value),
      speed,
      power: ArchiveOmfQuantized::of(definition.power),
      blend: ArchiveOmfBlend::of(definition),
      target: ArchiveOmfTarget::of(definition.bone_or_part, is_fx, parts),
      flags: SkeletonMotionFlag::set_in(definition.flags),
      unnamed_flags: SkeletonMotionFlag::unnamed_in(definition.flags),
      marks: definition.marks.iter().map(ArchiveOmfMark::of).collect(),
      has_diverging_label: motion.has_diverging_label(),
    }
  }

  /// Returns the duration of `frames` in seconds at the format's fixed frame rate.
  pub fn get_duration_seconds(frames: u32) -> f32 {
    frames as f32 / SkeletonMotionPayload::SAMPLE_FPS
  }
}

#[cfg(test)]
mod tests {
  use xray_skeleton::{SkeletonMotion, SkeletonMotionDefinition, SkeletonMotionMark, SkeletonMotionPayload};

  use super::ArchiveOmfMotion;
  use crate::describe::omf::archive_omf_mark_interval::ArchiveOmfMarkInterval;
  use crate::describe::omf::archive_omf_target::ArchiveOmfTarget;

  fn definition(flags: u32, speed: f32) -> SkeletonMotionDefinition {
    SkeletonMotionDefinition {
      name: String::from("idle"),
      flags,
      bone_or_part: u16::MAX,
      motion: 0,
      speed,
      power: 1.0,
      accrue: 2.0,
      falloff: 2.0,
      marks: Vec::new(),
    }
  }

  fn skeleton_motion(definition: SkeletonMotionDefinition, label: &str, count: u32) -> SkeletonMotion {
    SkeletonMotion {
      definition,
      payload: SkeletonMotionPayload {
        label: String::from(label),
        count,
        keys: Vec::new(),
      },
    }
  }

  #[test]
  fn a_motion_takes_its_frames_from_the_payload_and_its_name_from_the_definition() {
    let motion: ArchiveOmfMotion = ArchiveOmfMotion::of(&skeleton_motion(definition(0, 1.0), "stale", 45), &[]);

    assert_eq!(motion.name, "idle");
    assert_eq!(motion.frames, 45);
    assert_eq!(motion.duration_seconds, 1.5);
    assert!(motion.has_diverging_label);
  }

  #[test]
  fn playback_time_is_the_span_divided_by_the_speed_the_engine_reads() {
    let motion: ArchiveOmfMotion = ArchiveOmfMotion::of(&skeleton_motion(definition(0, 2.0), "idle", 60), &[]);

    assert_eq!(motion.duration_seconds, 2.0);
    assert!(
      motion
        .playback_seconds
        .is_some_and(|seconds| (seconds - 1.0).abs() < 0.01)
    );
  }

  #[test]
  fn a_motion_the_engine_reads_no_speed_for_has_no_playback_time() {
    let motion: ArchiveOmfMotion = ArchiveOmfMotion::of(&skeleton_motion(definition(0, 0.0), "idle", 60), &[]);

    assert_eq!(motion.playback_seconds, None);
  }

  #[test]
  fn the_flag_word_decides_whether_the_target_is_a_part_or_a_bone() {
    let mut fx: SkeletonMotionDefinition = definition(1, 1.0);

    fx.bone_or_part = 0;

    assert_eq!(
      ArchiveOmfMotion::of(&skeleton_motion(fx, "idle", 1), &[]).target,
      ArchiveOmfTarget::Bone { index: 0, name: None }
    );

    let mut cycle: SkeletonMotionDefinition = definition(0, 1.0);

    cycle.bone_or_part = 0;

    assert_eq!(
      ArchiveOmfMotion::of(&skeleton_motion(cycle, "idle", 1), &[]).target,
      ArchiveOmfTarget::Part { index: 0, name: None }
    );
  }

  #[test]
  fn only_the_bits_a_definition_carries_are_named() {
    let motion: ArchiveOmfMotion =
      ArchiveOmfMotion::of(&skeleton_motion(definition(0b1_0000_0010, 1.0), "idle", 1), &[]);

    assert_eq!(motion.flags, vec![String::from("esmStopAtEnd")]);
    assert_eq!(motion.unnamed_flags, 0b1_0000_0000);
  }

  #[test]
  fn marks_are_carried_with_the_intervals_they_declare() {
    let mut definition: SkeletonMotionDefinition = definition(0, 1.0);

    definition.marks = vec![SkeletonMotionMark {
      name: String::from("Left foot"),
      terminator: String::from("\r\n"),
      intervals: vec![(0.1, 0.2)],
    }];

    let motion: ArchiveOmfMotion = ArchiveOmfMotion::of(&skeleton_motion(definition, "idle", 1), &[]);

    assert_eq!(motion.marks.len(), 1);
    assert_eq!(motion.marks[0].name, "Left foot");
    assert_eq!(
      motion.marks[0].intervals,
      vec![ArchiveOmfMarkInterval { from: 0.1, to: 0.2 }]
    );
  }
}
