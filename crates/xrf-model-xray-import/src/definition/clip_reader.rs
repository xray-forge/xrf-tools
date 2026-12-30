use xray_skeleton::{
  SkeletonMotion, SkeletonMotionDefinition, SkeletonMotionFlag, SkeletonMotionMark, SkeletonMotionPayload, SkeletonPart,
};
use xrf_model_definition::{ClipDefinition, ClipLayer, ClipMark};

use crate::definition::definition_name::DefinitionName;
use crate::definition::model_bones::ModelBones;

/// Reads how the motions of a bank play.
pub(crate) struct ClipReader {
  /// Written names of the bones that an effect names by index.
  bones: Vec<String>,
  root: usize,
  /// Names of the partitions, or none for a bank that has one, which is the whole body.
  masks: Vec<String>,
}

impl ClipReader {
  /// Creates a reader for a bank with the partitions `parts`, over the model's `bones`.
  pub(crate) fn new(bones: &ModelBones<'_>, parts: &[SkeletonPart]) -> Self {
    Self {
      bones: bones.names.clone(),
      root: bones.get_root(),
      masks: if parts.len() > 1 {
        DefinitionName::of_parts(parts)
      } else {
        Vec::new()
      },
    }
  }

  /// Reads how `motion` plays, for the clip `name`.
  pub(crate) fn read(&self, motion: &SkeletonMotion, name: &str) -> ClipDefinition {
    let definition: &SkeletonMotionDefinition = &motion.definition;
    let has_flag = |flag: SkeletonMotionFlag| flag.is_set_in(definition.flags);
    let target: usize = usize::from(definition.bone_or_part);
    let layer: Option<ClipLayer> = has_flag(SkeletonMotionFlag::Fx).then(|| ClipLayer {
      // The engine plays one without a bone on the root.
      bone: self
        .bones
        .get(target)
        .or_else(|| self.bones.get(self.root))
        .cloned()
        .unwrap_or_default(),
      weight: definition.power.max(0.0),
    });
    let speed: f32 = match SkeletonMotionDefinition::quantize(definition.speed) {
      0 => SkeletonMotionDefinition::DEFAULT_SPEED,
      _ => definition.speed,
    };
    // The engine blends an effect at the speed it plays at, and a cycle in real time.
    let pace: f32 = if layer.is_some() { speed } else { 1.0 };
    let blend_in: f32 = Self::read_blend(definition.accrue).map_or(0.0, |it| it / pace);

    ClipDefinition {
      name: name.to_owned(),
      // The engine never stops an effect at its end, whatever the flag says.
      is_looped: layer.is_some() || !has_flag(SkeletonMotionFlag::StopAtEnd),
      speed,
      blend_in,
      blend_out: Self::read_blend(definition.falloff)
        .filter(|_| !definition.is_falloff_replaced())
        .map_or(blend_in, |it| it / pace),
      is_idle: has_flag(SkeletonMotionFlag::Idle),
      is_synchronized: has_flag(SkeletonMotionFlag::SyncPart),
      has_root_motion: has_flag(SkeletonMotionFlag::RootMover),
      mask: self.masks.get(target).filter(|_| layer.is_none()).cloned(),
      layer,
      marks: definition
        .marks
        .iter()
        .flat_map(|it| Self::read_mark(it, motion.payload.count))
        .collect(),
    }
  }

  /// Converts the share of a blend done in a second to the seconds it takes, or `None` for one that the engine keeps as
  /// zero.
  fn read_blend(rate: f32) -> Option<f32> {
    (SkeletonMotionDefinition::quantize(rate) > 0).then(|| {
      1.0
        / (SkeletonMotionDefinition::BLEND_RANGE_EXTENSION
          * rate.min(SkeletonMotionDefinition::get_quantized_maximum()))
    })
  }

  /// Reads each interval of a mark as a mark of its own in a clip of `frames`, or one that never happens.
  fn read_mark(mark: &SkeletonMotionMark, frames: u32) -> Vec<ClipMark> {
    let length: f32 = frames.saturating_sub(1) as f32 / SkeletonMotionPayload::SAMPLE_FPS;
    let create = |interval: Option<[f32; 2]>| ClipMark {
      name: mark.name.trim().to_owned(),
      interval,
    };

    if mark.intervals.is_empty() {
      return vec![create(None)];
    }

    mark
      .intervals
      .iter()
      .map(|(from, to)| {
        // Some start a moment before the clip or end in the frame past its last.
        create(Some(if length > 0.0 {
          [from, to].map(|it| (it / length).clamp(0.0, 1.0))
        } else {
          [0.0, 1.0]
        }))
      })
      .collect()
  }
}
