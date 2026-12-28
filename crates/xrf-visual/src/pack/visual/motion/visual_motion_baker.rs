use xray_ogf::{OgfBone, OgfBoneIkData};
use xray_skeleton::{
  SkeletonBoneMotion, SkeletonMotion, SkeletonMotionDefinition, SkeletonMotionPayload, SkeletonPart, SkeletonPartBone,
};
use xrf_error::{XrfError, XrfResult};

use crate::data::visual::skeleton::bind_transform::BindTransform;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::visual::motion::visual_motion_bake::VisualMotionBake;
use crate::pack::visual::motion::visual_motion_pose::VisualMotionPose;
use crate::pack::visual::visual_skeleton::VisualSkeleton;

/// Poses motions onto a skeleton as model-space bone transforms in renderer space, [`VisualTransform::FLOATS`] floats a
/// bone.
pub struct VisualMotionBaker;

impl VisualMotionBaker {
  /// Bakes every frame of one motion.
  ///
  /// # Errors
  ///
  /// Returns an error when the bind records do not match the bones, or the motion's key payload does not match the
  /// partitions.
  pub fn bake(
    bones: &[OgfBone],
    binds: &[OgfBoneIkData],
    parts: &[SkeletonPart],
    motion: &SkeletonMotion,
  ) -> XrfResult<VisualMotionPose> {
    let (runs, animated) = Self::decode_runs(bones, binds, parts, motion)?;
    let parents: Vec<Option<usize>> = VisualSkeleton::resolve_parents(bones);
    let bind_locals: Vec<BindTransform> = binds
      .iter()
      .map(|it| BindTransform::from_bind(&it.bind_rotation, &it.bind_position))
      .collect();

    let description: VisualMotionBake = Self::describe_runs(bones.len(), &motion.definition, &runs, &animated);
    let frame_count: usize = description.frame_count as usize;
    let mut transforms: Vec<f32> = Vec::with_capacity(frame_count * bones.len() * VisualTransform::FLOATS);

    for frame in 0..frame_count {
      let locals: Vec<BindTransform> = (0..bones.len())
        .map(|index| match animated[index] {
          Some(run) => BindTransform::from_key(&runs[run].get_rotation(frame), runs[run].get_translation(frame)),
          None => bind_locals[index].clone(),
        })
        .collect();

      for transform in BindTransform::compose_chain(&locals, &parents) {
        // The identity keeps the skin of a bone without a root in model space instead of collapsing it to a point.
        let posed: VisualTransform = transform
          .as_ref()
          .unwrap_or(&BindTransform::identity())
          .to_renderer_space();

        transforms.extend(posed.to_floats());
      }
    }

    Ok(VisualMotionPose {
      description,
      transforms: transforms.into(),
    })
  }

  /// Describes a motion as [`Self::bake`] would bake it, decoding its keys but posing no frame.
  ///
  /// # Errors
  ///
  /// Returns an error in the same cases as [`Self::bake`].
  pub fn describe(
    bones: &[OgfBone],
    binds: &[OgfBoneIkData],
    parts: &[SkeletonPart],
    motion: &SkeletonMotion,
  ) -> XrfResult<VisualMotionBake> {
    let (runs, animated) = Self::decode_runs(bones, binds, parts, motion)?;

    Ok(Self::describe_runs(bones.len(), &motion.definition, &runs, &animated))
  }

  /// Decodes a motion's key runs and finds the run that drives each bone.
  fn decode_runs(
    bones: &[OgfBone],
    binds: &[OgfBoneIkData],
    parts: &[SkeletonPart],
    motion: &SkeletonMotion,
  ) -> XrfResult<(Vec<SkeletonBoneMotion>, Vec<Option<usize>>)> {
    if binds.len() != bones.len() {
      return Err(XrfError::invalid(format!(
        "Motion '{}' cannot be posed: {} bones carry {} bind records",
        motion.get_name(),
        bones.len(),
        binds.len()
      )));
    }

    let runs: Vec<SkeletonBoneMotion> = motion
      .payload
      .decode_bone_motions(SkeletonPart::count_bones(parts))
      .map_err(|error| XrfError::invalid(format!("Motion '{}' cannot be posed: {error}", motion.get_name())))?;

    // Runs are matched to bones by name, as `find_bone_id` does (`SkeletonMotions.cpp:106`), because partitions
    // normally order bones differently from the bone chunk.
    let animated: Vec<Option<usize>> = Self::resolve_animated_bones(bones, parts, runs.len());

    Ok((runs, animated))
  }

  /// Describes the bake of decoded runs for a skeleton of `bones` bones.
  fn describe_runs(
    bones: usize,
    definition: &SkeletonMotionDefinition,
    runs: &[SkeletonBoneMotion],
    animated: &[Option<usize>],
  ) -> VisualMotionBake {
    let frame_count: usize = Self::count_posed_frames(runs);

    VisualMotionBake {
      name: definition.name.clone(),
      frame_count: frame_count as u32,
      bone_count: bones as u32,
      duration: frame_count as f32 / (SkeletonMotionPayload::SAMPLE_FPS * definition.get_playback_speed()),
      speed: definition.speed,
      animated_bone_count: animated.iter().filter(|it| it.is_some()).count() as u32,
      floats_per_bone: VisualTransform::FLOATS as u32,
    }
  }

  /// Returns the length of the longest key stream, or 1 without runs.
  fn count_posed_frames(runs: &[SkeletonBoneMotion]) -> usize {
    runs
      .iter()
      .map(|it| it.rotations.len().max(it.translations.len()))
      .max()
      .unwrap_or(1)
  }

  /// Finds the key run that drives each bone, by name.
  fn resolve_animated_bones(bones: &[OgfBone], parts: &[SkeletonPart], run_count: usize) -> Vec<Option<usize>> {
    let mut animated: Vec<Option<usize>> = vec![None; bones.len()];

    for part in parts {
      for SkeletonPartBone { name, run } in &part.bones {
        let run: usize = *run as usize;

        if run >= run_count {
          continue;
        }

        // The engine lowercases both names before comparing them (`SkeletonMotions.cpp`, `SkeletonCustom.cpp`).
        if let Some(bone) = bones.iter().position(|it| it.name.eq_ignore_ascii_case(name)) {
          animated[bone] = Some(run);
        }
      }
    }

    animated
  }
}
