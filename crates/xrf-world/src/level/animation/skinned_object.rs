use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use xrf_collections::HashMap;
use xrf_math::glam::Mat4;
use xrf_visual::{AnimatedSkeleton, AnimationClip, AnimationMixer, BoneVisibility};

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::host::spawn::world_model_skeleton::WorldModelSkeleton;
use crate::level::animation::posed_skeleton::PosedSkeleton;
use crate::level::animation::skin_rows::SkinRows;
use crate::level::animation::stood_pose::StoodPose;

/// Skinned object of a level's scene: its posed skeleton, place and visual, its host's cycles or the scene's pose, and
/// its hidden bones.
pub(crate) struct SkinnedObject {
  pub(crate) skeleton: PosedSkeleton,
  pub(crate) transform: Mat4,
  pub(crate) visual: Arc<str>,
  /// Mixer of the host's cycles; `None` for an object in the scene's pose.
  pub(crate) mixer: Option<AnimationMixer>,
  /// Cycles named this frame, played once the visual's skeleton is read.
  pub(crate) cycles: Vec<WorldHostCycle>,
  /// Bones the host set this frame in place of the cycles, taken when the object is posed.
  pub(crate) given: Option<Arc<[Mat4]>>,
  /// Host bones used by the last pose, if any.
  stood_by: Option<Arc<[Mat4]>>,
  /// Start number each motion last played under; a different one restarts it.
  plays: HashMap<Arc<str>, u64>,
  /// Scene pose last applied; `None` before the first.
  stood: Option<StoodPose>,
  /// Host's changes of bone visibility, in order.
  bone_visibility: Vec<BoneVisibility>,
  /// Indices of the hidden bones; `None` until the visual's skeleton is read.
  hidden_bones: Option<Vec<u32>>,
}

impl SkinnedObject {
  /// Creates an object of `visual` at `transform`, in the scene's pose.
  pub(crate) fn new(skeleton: &WorldModelSkeleton, visual: &Arc<str>, transform: Mat4) -> Self {
    Self {
      skeleton: PosedSkeleton::new(skeleton),
      transform,
      visual: Arc::clone(visual),
      mixer: None,
      cycles: Vec::new(),
      given: None,
      stood_by: None,
      plays: HashMap::new(),
      stood: None,
      bone_visibility: Vec::new(),
      hidden_bones: Some(Vec::new()),
    }
  }

  /// Plays the host's cycles with `mixer`, if given, instead of the scene's pose.
  pub(crate) fn with_mixer(mut self, mixer: Option<AnimationMixer>) -> Self {
    self.mixer = mixer;
    self
  }

  /// Applies `bone_visibility` once the visual's skeleton is read.
  pub(crate) fn with_bone_visibility(mut self, bone_visibility: Vec<BoneVisibility>) -> Self {
    self.hidden_bones = bone_visibility.is_empty().then(Vec::new);
    self.bone_visibility = bone_visibility;
    self
  }

  /// Returns whether posing the object as `scene` asks needs its visual's skeleton, to play a motion or find hidden
  /// bones.
  pub(crate) fn needs_skeleton(&self, scene: &WorldModelPose) -> bool {
    self.mixer.is_some() || self.hidden_bones.is_none() || scene.motion.is_some()
  }

  /// Poses the object `step` after the last frame, by its host's cycles or bones, else as `scene` asks.
  ///
  /// `skeleton` is `None` while it is being read. Returns `None` when the pose has not changed.
  pub(crate) fn pose(
    &mut self,
    skeleton: Option<&Arc<AnimatedSkeleton>>,
    scene: &WorldModelPose,
    step: Duration,
  ) -> Option<SkinRows> {
    let is_newly_hidden: bool = self.find_hidden_bones(skeleton);

    self.play_cycles(skeleton);

    let given: Option<Arc<[Mat4]>> = self.given.take();
    let is_same_source: bool = match (&given, &self.stood_by) {
      (Some(given), Some(stood_by)) => Arc::ptr_eq(given, stood_by),
      (None, None) => true,
      _ => false,
    };
    let is_settled: bool = self.skeleton.is_settled() && !is_newly_hidden && is_same_source;

    self.stood_by.clone_from(&given);

    if let Some(bones) = given {
      if let Some(mixer) = &mut self.mixer {
        mixer.advance(step.as_secs_f32());
      }

      let hidden: &[u32] = self.hidden_bones.as_deref().unwrap_or_default();

      return (!is_settled).then(|| self.skeleton.stand(&bones, hidden));
    }

    let transforms: Option<Vec<f32>> = match &mut self.mixer {
      Some(mixer) => {
        if mixer.is_empty() && is_settled {
          return None;
        }

        mixer.advance(step.as_secs_f32());
        skeleton
          .filter(|_| !mixer.is_empty())
          .map(|skeleton| mixer.pose(skeleton))
      }
      None => {
        let clip: Option<AnimationClip> = scene.motion.as_deref().and_then(|motion| skeleton?.find_clip(motion));

        if is_settled && self.is_stood(scene, clip.as_ref()) {
          return None;
        }

        self.stood = Some(StoodPose {
          pose: scene.clone(),
          is_motion_found: clip.is_some(),
        });
        clip
          .filter(|clip| scene.frame < clip.count_frames())
          .zip(skeleton)
          .map(|(clip, skeleton)| skeleton.pose_clip(&clip, clip.get_frame_time(scene.frame)))
      }
    };
    let own: &[u32] = self.hidden_bones.as_deref().unwrap_or_default();
    let hidden: Cow<'_, [u32]> = match self.mixer {
      Some(_) => Cow::Borrowed(own),
      None if own.is_empty() => Cow::Borrowed(&scene.hidden_bones),
      None => Cow::Owned(scene.hidden_bones.iter().chain(own).copied().collect()),
    };

    Some(self.skeleton.pose(transforms.as_deref(), &hidden))
  }

  /// Returns whether the object already has the pose `scene` asks, with its motion found then as `clip` is now.
  fn is_stood(&self, scene: &WorldModelPose, clip: Option<&AnimationClip>) -> bool {
    self
      .stood
      .as_ref()
      .is_some_and(|stood| stood.is_motion_found == clip.is_some() && stood.pose == *scene)
  }

  /// Finds the hidden bones once the visual's skeleton is read, and returns whether it did.
  fn find_hidden_bones(&mut self, skeleton: Option<&Arc<AnimatedSkeleton>>) -> bool {
    let Some(skeleton) = skeleton.filter(|_| self.hidden_bones.is_none()) else {
      return false;
    };

    self.hidden_bones = Some(skeleton.list_hidden_bones(&self.bone_visibility));

    true
  }

  /// Plays the cycles named since the last pose, restarting each whose `play` differs from its last one.
  fn play_cycles(&mut self, skeleton: Option<&Arc<AnimatedSkeleton>>) {
    let Some(mixer) = &mut self.mixer else {
      return;
    };

    for WorldHostCycle {
      motion,
      fallback,
      rate,
      play,
      ..
    } in self.cycles.drain(..)
    {
      let Some(clip) = skeleton.and_then(|skeleton| {
        skeleton
          .find_clip(&motion)
          .or_else(|| fallback.and_then(|fallback| skeleton.find_clip(&fallback)))
      }) else {
        continue;
      };
      let last: Option<u64> = self.plays.insert(motion, play);

      if last.is_some_and(|last| last != play) {
        mixer.restart(&clip, rate);
      } else {
        mixer.play(&clip, rate);
      }
    }
  }
}
