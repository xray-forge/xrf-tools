use std::sync::Arc;

use xrf_skeleton::{Bone, Clip, ClipMask, ClipTrack, Skeleton};

use crate::animation::animation_clip::AnimationClip;
use crate::animation::animation_clip_info::AnimationClipInfo;
use crate::animation::animation_library::AnimationLibrary;
use crate::animation::bone_key::BoneKey;
use crate::animation::bone_visibility::BoneVisibility;
use crate::data::visual::skeleton::bind_transform::BindTransform;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;

/// Track that drives each bone of a skeleton in one library, or `None`.
type BoneTracks = Arc<[Option<usize>]>;

/// Skeleton of a skinned visual with the motion libraries it plays.
///
/// Poses are model-space bone transforms in renderer space, [`VisualTransform::FLOATS`] floats a bone, laid out as a
/// motion bake writes them.
pub struct AnimatedSkeleton {
  skeleton: Skeleton,
  parents: Vec<Option<usize>>,
  binds: Vec<BindTransform>,
  /// Partition of each bone in the last library that has any, or `None` for a bone in no partition.
  partitions: Vec<Option<u16>>,
  /// Partitions of a motion that names none: all of them, or a single `None` when there are no partitions.
  every_partition: Arc<[Option<u16>]>,
  /// One-element list per partition, shared by the clips that play on it alone.
  lone_partitions: Vec<Arc<[Option<u16>]>>,
  /// Libraries in search order, each with the track that drives each bone.
  libraries: Vec<(Arc<AnimationLibrary>, BoneTracks)>,
}

impl AnimatedSkeleton {
  /// Creates a skeleton that plays the motions of `libraries`, searched in order. Its partitions are the masks of the
  /// last library that has any, which is the first of X-Ray's motion banks (xray16: `CKinematicsAnimated::Load`).
  pub fn new(skeleton: Skeleton, libraries: Vec<Arc<AnimationLibrary>>) -> Self {
    let masks: &[ClipMask] = libraries
      .iter()
      .rev()
      .map(|library| library.get_masks())
      .find(|masks| !masks.is_empty())
      .unwrap_or_default();
    let partitions: Vec<Option<u16>> = skeleton
      .bones
      .iter()
      .map(|bone| {
        masks
          .iter()
          .position(|mask| mask.bones.iter().any(|name| name.eq_ignore_ascii_case(&bone.name)))
          .map(|mask| mask as u16)
      })
      .collect();
    let every_partition: Arc<[Option<u16>]> = if masks.is_empty() {
      Arc::from([None])
    } else {
      (0..masks.len()).map(|mask| Some(mask as u16)).collect()
    };
    let lone_partitions: Vec<Arc<[Option<u16>]>> =
      (0..masks.len()).map(|mask| Arc::from([Some(mask as u16)])).collect();

    Self {
      parents: skeleton.bones.iter().map(|bone| bone.parent).collect(),
      binds: skeleton
        .bones
        .iter()
        .map(|bone| BindTransform::from(&bone.bind))
        .collect(),
      partitions,
      every_partition,
      lone_partitions,
      libraries: libraries
        .into_iter()
        .map(|library| {
          let tracks: BoneTracks = Self::resolve_tracks(&skeleton, library.get_bones()).into();

          (library, tracks)
        })
        .collect(),
      skeleton,
    }
  }

  /// Returns the number of bones.
  pub fn count_bones(&self) -> usize {
    self.parents.len()
  }

  /// Returns what each bone is (`LL_GetData`): its shape, surface, joint and mass.
  pub fn get_bones(&self) -> &[Bone] {
    &self.skeleton.bones
  }

  /// Finds a bone by name, ignoring case as `LL_BoneID` does.
  pub fn find_bone(&self, name: &str) -> Option<usize> {
    self.skeleton.find_bone(name)
  }

  /// Returns the name of a bone (`LL_BoneName_dbg`), or `None` for an index out of range.
  pub fn get_bone_name(&self, bone: usize) -> Option<&str> {
    self.skeleton.bones.get(bone).map(|bone| bone.name.as_str())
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
  /// cannot be read.
  ///
  /// Cheap enough to call every frame: the clip shares the library's keys.
  pub fn find_clip(&self, name: &str) -> Option<AnimationClip> {
    self.libraries.iter().find_map(|(library, bones)| {
      let index: usize = library.find(name)?;
      let tracks: Arc<[ClipTrack]> = library.read_tracks(index)?;
      let clip: &Arc<Clip> = library.get_clip(index);
      let partitions: Arc<[Option<u16>]> = match clip.mask {
        None => Arc::clone(&self.every_partition),
        Some(mask) => self
          .lone_partitions
          .get(usize::from(mask))
          .map_or_else(|| Arc::from([Some(mask)]), Arc::clone),
      };

      Some(AnimationClip {
        clip: Arc::clone(clip),
        tracks,
        bones: Arc::clone(bones),
        partitions,
      })
    })
  }

  /// Finds the length, speed and marks of a motion without reading its keys.
  pub fn find_clip_info(&self, name: &str) -> Option<AnimationClipInfo> {
    self.libraries.iter().find_map(|(library, _)| {
      let index: usize = library.find(name)?;
      let clip: &Clip = library.get_clip(index);

      Some(AnimationClipInfo {
        length: clip.get_length(),
        speed: clip.speed,
        is_stopped_at_end: !clip.is_looped,
        marks: clip.marks.clone(),
      })
    })
  }

  /// Returns the pose of `clip` at `time`; a bone the clip does not drive keeps its bind.
  pub fn pose_clip(&self, clip: &AnimationClip, time: f32) -> Vec<f32> {
    let locals: Vec<Option<BoneKey>> = (0..self.count_bones()).map(|bone| clip.sample(bone, time)).collect();

    self.compose(&locals)
  }

  /// Returns the first frame of a motion, found whatever the case of its name; `None` when it cannot be played or there
  /// are no bones.
  pub fn pose_start(&self, name: &str) -> Option<VisualRestPose> {
    let clip: AnimationClip = self.find_clip(&name.to_lowercase())?;

    VisualRestPose::of_floats(
      self.skeleton.bones.iter().map(|it| it.name.clone()).collect(),
      &self.pose_clip(&clip, 0.0),
    )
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
        Some(key) => BindTransform::from_key(&key.rotation, &key.translation).scaled(&key.scale),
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

  /// Finds the track that drives each bone, for tracks that move the bones named `names`, ignoring case as
  /// `find_bone_id` does.
  fn resolve_tracks(skeleton: &Skeleton, names: &[String]) -> Vec<Option<usize>> {
    let mut tracks: Vec<Option<usize>> = vec![None; skeleton.bones.len()];

    for (track, name) in names.iter().enumerate() {
      if let Some(bone) = skeleton.find_bone(name) {
        tracks[bone] = Some(track);
      }
    }

    tracks
  }
}
