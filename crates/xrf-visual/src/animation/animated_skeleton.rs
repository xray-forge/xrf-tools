use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_ogf::{OgfBone, OgfBoneIkData};
use xrf_skeleton::{SkeletonBoneMotion, SkeletonMotionDefinition, SkeletonMotionFlag, SkeletonPart, SkeletonPartBone};

use crate::animation::animation_clip::AnimationClip;
use crate::animation::animation_clip_info::AnimationClipInfo;
use crate::animation::animation_library::AnimationLibrary;
use crate::animation::bone_key::BoneKey;
use crate::animation::bone_visibility::BoneVisibility;
use crate::data::visual::skeleton::bind_transform::BindTransform;
use crate::data::visual::skeleton::visual_transform::VisualTransform;
use crate::pack::visual::visual_skeleton::VisualSkeleton;

/// The run that drives each bone of a skeleton in one library, or none.
type BoneRuns = Arc<[Option<usize>]>;

/// What a skinned visual plays motions on: its bones' parents and local binds, the partition each bone is in, and the
/// libraries it names, each with the run that drives each bone. Poses come out as model-space bone transforms in
/// renderer space, [`VisualTransform::FLOATS`] floats a bone, as a motion bake writes them.
pub struct AnimatedSkeleton {
  /// Each bone's name, which an attachment finds its bone by.
  names: Vec<String>,
  parents: Vec<Option<usize>>,
  binds: Vec<BindTransform>,
  /// Each bone's record as the visual gives it (`CBoneData`): its shape, game material, joint and mass.
  records: Vec<OgfBoneIkData>,
  /// Each bone's partition in the first library that has any, `None` for a bone none holds.
  partitions: Vec<Option<u16>>,
  /// Every partition a motion naming none plays on, or a lone `None` without partitions.
  every_partition: Arc<[Option<u16>]>,
  /// Each partition alone, what a motion naming it plays on, shared by every clip.
  lone_partitions: Vec<Arc<[Option<u16>]>>,
  /// Each library with the run that drives each bone, searched in order.
  libraries: Vec<(Arc<AnimationLibrary>, BoneRuns)>,
  /// Ini text the visual carries for its owner (`LL_UserData`): a creature's immunities and bone protection, its
  /// capture and particle bones.
  user_data: Option<String>,
}

impl AnimatedSkeleton {
  /// A motion's partition naming none, which plays on every partition, `BI_NONE`.
  const EVERY_PART: u16 = u16::MAX;

  /// A skeleton of `bones` with their `binds`, playing the motions of `libraries` in order.
  ///
  /// # Errors
  ///
  /// Returns an error when the bind records do not pair with the bones.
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

  /// Keeps `user_data` as the ini text its visual carries.
  pub fn with_user_data(mut self, user_data: Option<String>) -> Self {
    self.user_data = user_data;
    self
  }

  /// The ini text its visual carries (`LL_UserData`); `None` for a visual carrying none.
  pub fn get_user_data(&self) -> Option<&str> {
    self.user_data.as_deref()
  }

  /// How many bones it has.
  pub fn count_bones(&self) -> usize {
    self.parents.len()
  }

  /// Each bone's record, by bone, as `LL_GetData` reads it: the shape a shot strikes, its game material, its joint.
  pub fn get_records(&self) -> &[OgfBoneIkData] {
    &self.records
  }

  /// The bone of `name`, blind to case as `LL_BoneID` finds it; `None` for a name no bone has.
  pub fn find_bone(&self, name: &str) -> Option<usize> {
    self.names.iter().position(|bone| bone.eq_ignore_ascii_case(name))
  }

  /// The name of bone `bone` (`LL_BoneName_dbg`); `None` past its bones.
  pub fn get_bone_name(&self, bone: usize) -> Option<&str> {
    self.names.get(bone).map(String::as_str)
  }

  /// The bones `visibility` leaves hidden, ascending: every bone starts shown, then each entry in turn shows or hides
  /// its bone and every bone under it, so a later entry overrides an earlier one where they overlap. An entry naming no
  /// bone of this skeleton sets nothing.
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

  /// Whether `bone` is `top` or hangs under it; the walk up stops after as many steps as there are bones, so a cycle
  /// of parents cannot hold it.
  fn is_under(&self, bone: usize, top: usize) -> bool {
    std::iter::successors(Some(bone), |index| self.parents[*index])
      .take(self.count_bones())
      .any(|index| index == top)
  }

  /// Every motion it can play, the first library's first, each name once.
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

  /// The motion of `name` ready to play, from the first library holding it; `None` where none does or its keys cannot
  /// be decoded. Cheap enough to ask every frame: it shares the library's keys and name and the skeleton's partitions.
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

  /// How the motion of `name` plays and what it marks, from the first library holding it, without decoding its keys;
  /// `None` where none holds it.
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

  /// Every bone where `clip` stands it at `time`, its bind where the clip does not drive it, as model-space transforms.
  pub fn pose_clip(&self, clip: &AnimationClip, time: f32) -> Vec<f32> {
    let locals: Vec<Option<BoneKey>> = (0..self.count_bones()).map(|bone| clip.sample(bone, time)).collect();

    self.compose(&locals)
  }

  /// Every bone where the clip `select` names for its partition stands it at the time given with it, its bind where
  /// `select` names none or the clip does not drive it, as model-space transforms: one clip a partition and no blend, as
  /// a stalker's legs, torso and head play apart. `select` is asked once a bone, so the caller owns which clip plays
  /// where and how its time moves.
  pub fn pose_partitions<'a>(&self, select: impl Fn(Option<u16>) -> Option<(&'a AnimationClip, f32)>) -> Vec<f32> {
    let locals: Vec<Option<BoneKey>> = (0..self.count_bones())
      .map(|bone| select(self.partitions[bone]).and_then(|(clip, time)| clip.sample(bone, time)))
      .collect();

    self.compose(&locals)
  }

  /// The bone `bone` hangs from; `None` for a root or past its bones.
  pub fn get_parent(&self, bone: usize) -> Option<usize> {
    self.parents.get(bone).copied().flatten()
  }

  /// Whether `bone` hangs from no other.
  pub(crate) fn is_root(&self, bone: usize) -> bool {
    self.parents[bone].is_none()
  }

  /// The partition `bone` is in.
  pub(crate) fn get_partition(&self, bone: usize) -> Option<u16> {
    self.partitions[bone]
  }

  /// Model-space transforms of local keys composed from the roots down, each bone without a key at its bind, and the
  /// identity for one whose chain reaches no root.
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

  /// The run that drives each bone in a library of `parts`, by name and blind to case, as `find_bone_id` resolves it.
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
