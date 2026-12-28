use std::sync::Arc;

use xray_ogf::{OgfBone, OgfBoneIkData};
use xray_skeleton::{SkeletonBoneMotion, SkeletonMotionDefinition, SkeletonMotionFlag, SkeletonPart, SkeletonPartBone};
use xrf_error::{XrfError, XrfResult};

use crate::animation::animation_clip::AnimationClip;
use crate::animation::animation_clip_info::AnimationClipInfo;
use crate::animation::animation_library::AnimationLibrary;
use crate::animation::bone_key::BoneKey;
use crate::animation::bone_visibility::BoneVisibility;
use crate::data::visual::skeleton::bind_transform::BindTransform;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::visual::visual_skeleton::VisualSkeleton;

/// Key run that drives each bone of a skeleton in one library, or `None`.
type BoneRuns = Arc<[Option<usize>]>;

/// Skeleton of a skinned visual with the motion libraries it plays.
///
/// Poses are model-space bone transforms in renderer space, [`VisualTransform::FLOATS`] floats a bone, laid out as a
/// motion bake writes them.
pub struct AnimatedSkeleton {
  /// Name of each bone.
  names: Vec<String>,
  parents: Vec<Option<usize>>,
  binds: Vec<BindTransform>,
  /// Record of each bone (`CBoneData`): shape, game material, joint and mass.
  records: Vec<OgfBoneIkData>,
  /// Partition of each bone in the first library that has any, or `None` for a bone in no partition.
  partitions: Vec<Option<u16>>,
  /// Partitions of a motion that names none: all of them, or a single `None` when there are no partitions.
  every_partition: Arc<[Option<u16>]>,
  /// One-element list per partition, shared by the clips that play on it alone.
  lone_partitions: Vec<Arc<[Option<u16>]>>,
  /// Libraries in search order, each with the run that drives each bone.
  libraries: Vec<(Arc<AnimationLibrary>, BoneRuns)>,
  /// Ini text of the visual (`LL_UserData`), such as a creature's immunities, bone protection, and capture and particle
  /// bones.
  user_data: Option<String>,
}

impl AnimatedSkeleton {
  /// Partition value of a motion that plays on every partition, `BI_NONE`.
  const EVERY_PART: u16 = u16::MAX;

  /// Creates a skeleton of `bones` that plays the motions of `libraries`, searched in order.
  ///
  /// # Errors
  ///
  /// Returns an error when the number of `binds` differs from the number of `bones`.
  pub fn new(bones: &[OgfBone], binds: &[OgfBoneIkData], libraries: Vec<Arc<AnimationLibrary>>) -> XrfResult<Self> {
    if binds.len() != bones.len() {
      return Err(XrfError::invalid(format!(
        "A skeleton of {} bones carries {} bind records",
        bones.len(),
        binds.len()
      )));
    }

    let parts: &[SkeletonPart] = libraries
      .iter()
      .map(|library| library.get_parts())
      .find(|parts| !parts.is_empty())
      .unwrap_or_default();
    let partitions: Vec<Option<u16>> = bones
      .iter()
      .map(|bone| {
        parts
          .iter()
          .position(|part| part.list_bone_names().any(|name| name.eq_ignore_ascii_case(&bone.name)))
          .map(|part| part as u16)
      })
      .collect();
    let every_partition: Arc<[Option<u16>]> = if parts.is_empty() {
      Arc::from([None])
    } else {
      (0..parts.len()).map(|part| Some(part as u16)).collect()
    };
    let lone_partitions: Vec<Arc<[Option<u16>]>> =
      (0..parts.len()).map(|part| Arc::from([Some(part as u16)])).collect();

    Ok(Self {
      names: bones.iter().map(|bone| bone.name.clone()).collect(),
      parents: VisualSkeleton::resolve_parents(bones),
      binds: binds
        .iter()
        .map(|it| BindTransform::from_bind(&it.bind_rotation, &it.bind_position))
        .collect(),
      records: binds.to_vec(),
      partitions,
      every_partition,
      lone_partitions,
      libraries: libraries
        .into_iter()
        .map(|library| {
          let runs: BoneRuns = Self::resolve_runs(bones, library.get_parts()).into();

          (library, runs)
        })
        .collect(),
      user_data: None,
    })
  }

  /// Sets the ini text of the visual.
  pub fn with_user_data(mut self, user_data: Option<String>) -> Self {
    self.user_data = user_data;
    self
  }

  /// Returns the ini text of the visual (`LL_UserData`), if any.
  pub fn get_user_data(&self) -> Option<&str> {
    self.user_data.as_deref()
  }

  /// Returns the number of bones.
  pub fn count_bones(&self) -> usize {
    self.parents.len()
  }

  /// Returns the record of each bone (`LL_GetData`): shape, game material, joint and mass.
  pub fn get_records(&self) -> &[OgfBoneIkData] {
    &self.records
  }

  /// Finds a bone by name, ignoring case as `LL_BoneID` does.
  pub fn find_bone(&self, name: &str) -> Option<usize> {
    self.names.iter().position(|bone| bone.eq_ignore_ascii_case(name))
  }

  /// Returns the name of a bone (`LL_BoneName_dbg`), or `None` for an index out of range.
  pub fn get_bone_name(&self, bone: usize) -> Option<&str> {
    self.names.get(bone).map(String::as_str)
  }

  /// Returns the bones that `visibility` leaves hidden, in ascending order.
  ///
  /// Every bone starts shown. Each entry in turn shows or hides its bone and every bone under it, so a later entry
  /// overrides an earlier one. An entry naming an unknown bone is ignored.
  pub fn list_hidden_bones(&self, visibility: &[BoneVisibility]) -> Vec<u32> {
    let mut is_shown: Vec<bool> = vec![true; self.count_bones()];

    for BoneVisibility { bone, is_visible } in visibility {
      let Some(top) = self.find_bone(bone) else {
        continue;
      };

      for (index, shown) in is_shown.iter_mut().enumerate() {
        if self.is_under(index, top) {
          *shown = *is_visible;
        }
      }
    }

    is_shown
      .iter()
      .enumerate()
      .filter(|(_, shown)| !**shown)
      .filter_map(|(index, _)| u32::try_from(index).ok())
      .collect()
  }

  /// Returns whether `bone` is `top` or one of its descendants.
  ///
  /// The walk takes at most as many steps as there are bones, so a cycle of parents still ends.
  fn is_under(&self, bone: usize, top: usize) -> bool {
    std::iter::successors(Some(bone), |index| self.parents[*index])
      .take(self.count_bones())
      .any(|index| index == top)
  }

  /// Returns the name of every playable motion once, in library order.
  pub fn list_motions(&self) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();

    for (library, _) in &self.libraries {
      for name in library.list_names() {
        if !names.contains(&name) {
          names.push(name);
        }
      }
    }

    names
  }

  /// Finds a motion by name in the first library holding it, ready to play; `None` when no library holds it or its keys
  /// cannot be decoded.
  ///
  /// Cheap enough to call every frame: the clip shares the library's decoded keys.
  pub fn find_clip(&self, name: &str) -> Option<AnimationClip> {
    self.libraries.iter().find_map(|(library, bones)| {
      let index: usize = library.find(name)?;
      let runs: Arc<[SkeletonBoneMotion]> = library.decode(index)?;
      let (label, definition): (&Arc<str>, &SkeletonMotionDefinition) = library.get_definition(index);
      let partitions: Arc<[Option<u16>]> = match definition.bone_or_part {
        Self::EVERY_PART => Arc::clone(&self.every_partition),
        part => self
          .lone_partitions
          .get(usize::from(part))
          .map_or_else(|| Arc::from([Some(part)]), Arc::clone),
      };

      Some(AnimationClip::new(
        (label, definition),
        (runs, Arc::clone(bones)),
        (partitions, library.get_frames(index)),
      ))
    })
  }

  /// Finds the length, speed and marks of a motion without decoding its keys.
  pub fn find_clip_info(&self, name: &str) -> Option<AnimationClipInfo> {
    self.libraries.iter().find_map(|(library, _)| {
      let index: usize = library.find(name)?;
      let (_, definition): (&Arc<str>, &SkeletonMotionDefinition) = library.get_definition(index);

      Some(AnimationClipInfo {
        length: AnimationClip::get_frame_time(library.get_frames(index)),
        speed: definition.get_playback_speed(),
        is_stopped_at_end: SkeletonMotionFlag::StopAtEnd.is_set_in(definition.flags),
        marks: definition
          .marks
          .iter()
          .map(|mark| (mark.name.clone(), mark.intervals.clone()))
          .collect(),
      })
    })
  }

  /// Returns the pose of `clip` at `time`; a bone the clip does not drive keeps its bind.
  pub fn pose_clip(&self, clip: &AnimationClip, time: f32) -> Vec<f32> {
    let locals: Vec<Option<BoneKey>> = (0..self.count_bones()).map(|bone| clip.sample(bone, time)).collect();

    self.compose(&locals)
  }

  /// Returns a pose with one clip per partition and no blending.
  ///
  /// `select` is called once per bone with its partition and returns the clip and its time. A bone keeps its bind when
  /// `select` returns `None` or the clip does not drive it.
  pub fn pose_partitions<'a>(&self, select: impl Fn(Option<u16>) -> Option<(&'a AnimationClip, f32)>) -> Vec<f32> {
    let locals: Vec<Option<BoneKey>> = (0..self.count_bones())
      .map(|bone| select(self.partitions[bone]).and_then(|(clip, time)| clip.sample(bone, time)))
      .collect();

    self.compose(&locals)
  }

  /// Returns the parent of a bone, or `None` for a root or an index out of range.
  pub fn get_parent(&self, bone: usize) -> Option<usize> {
    self.parents.get(bone).copied().flatten()
  }

  /// Returns whether a bone has no parent.
  pub(crate) fn is_root(&self, bone: usize) -> bool {
    self.parents[bone].is_none()
  }

  /// Returns the partition of a bone.
  pub(crate) fn get_partition(&self, bone: usize) -> Option<u16> {
    self.partitions[bone]
  }

  /// Composes local keys into model-space transforms from the roots down.
  ///
  /// A bone without a key takes its bind; one whose chain reaches no root takes the identity.
  pub(crate) fn compose(&self, locals: &[Option<BoneKey>]) -> Vec<f32> {
    let locals: Vec<BindTransform> = locals
      .iter()
      .zip(&self.binds)
      .map(|(key, bind)| match key {
        Some(key) => BindTransform::from_key(&key.rotation, &key.translation),
        None => bind.clone(),
      })
      .collect();
    let mut transforms: Vec<f32> = Vec::with_capacity(locals.len() * VisualTransform::FLOATS);

    for transform in BindTransform::compose_chain(&locals, &self.parents) {
      transforms.extend(
        transform
          .as_ref()
          .unwrap_or(&BindTransform::identity())
          .to_renderer_space()
          .to_floats(),
      );
    }

    transforms
  }

  /// Finds the run that drives each bone in a library of `parts`, by name and ignoring case as `find_bone_id` does.
  fn resolve_runs(bones: &[OgfBone], parts: &[SkeletonPart]) -> Vec<Option<usize>> {
    let mut runs: Vec<Option<usize>> = vec![None; bones.len()];

    for SkeletonPartBone { name, run } in parts.iter().flat_map(|part| &part.bones) {
      if let Some(bone) = bones.iter().position(|it| it.name.eq_ignore_ascii_case(name)) {
        runs[bone] = Some(*run as usize);
      }
    }

    runs
  }
}
