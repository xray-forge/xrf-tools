use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use xrf_collections::HashMap;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderModelSkeleton;
use xrf_visual::{AnimatedSkeleton, AnimationClip, AnimationMixer, BoneVisibility};

use crate::contract::level::world_model_pose::WorldModelPose;
use crate::host::object::world_host_cycle::WorldHostCycle;
use crate::level::animation::posed_skeleton::PosedSkeleton;
use crate::level::animation::skin_rows::SkinRows;
use crate::level::animation::stood_pose::StoodPose;

/// One skinned object standing in a level's scene: its skeleton as posed, where it stands, its visual, the cycles its
/// host plays on it, or the scene's pose it last stood in, and the bones its host hides.
pub(crate) struct SkinnedObject {
  pub(crate) skeleton: PosedSkeleton,
  pub(crate) transform: Mat4,
  pub(crate) visual: Arc<str>,
  /// What its host plays on it; `None` for one the scene's pose stands.
  pub(crate) mixer: Option<AnimationMixer>,
  /// Cycles its host named this frame, played once its visual's skeleton is read.
  pub(crate) cycles: Vec<WorldHostCycle>,
  /// The bones its host stands this frame in place of its cycles, taken as it is posed.
  pub(crate) given: Option<Arc<[Mat4]>>,
  /// The bones it was last posed by when its host stood them.
  stood_by: Option<Arc<[Mat4]>>,
  /// The start each motion last played under, which a cycle naming another restarts.
  plays: HashMap<Arc<str>, u64>,
  /// The scene's pose it last stood in; none before the first.
  stood: Option<StoodPose>,
  /// The bones its host shows or hides, in order.
  bone_visibility: Vec<BoneVisibility>,
  /// The bones that leaves hidden, by index; `None` until its visual's skeleton is read to find them.
  hidden_bones: Option<Vec<u32>>,
}

impl SkinnedObject {
  /// An object of `visual` with `skeleton` where `transform` stands it, in the scene's pose.
  pub(crate) fn new(skeleton: &RenderModelSkeleton, visual: &Arc<str>, transform: Mat4) -> Self {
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

  /// Plays its host's cycles by `mixer` when given, rather than standing in the scene's pose.
  pub(crate) fn with_mixer(mut self, mixer: Option<AnimationMixer>) -> Self {
    self.mixer = mixer;
    self
  }

  /// Shows or hides its bones as `bone_visibility` sets them, once its visual's skeleton is read.
  pub(crate) fn with_bone_visibility(mut self, bone_visibility: Vec<BoneVisibility>) -> Self {
    self.hidden_bones = bone_visibility.is_empty().then(Vec::new);
    self.bone_visibility = bone_visibility;
    self
  }

  /// Whether posing it as `scene` asks plays a motion or finds its hidden bones, for which its visual's skeleton is
  /// read.
  pub(crate) fn needs_skeleton(&self, scene: &WorldModelPose) -> bool {
    self.mixer.is_some() || self.hidden_bones.is_none() || scene.motion.is_some()
  }

  /// Poses it `step` after the last frame by its visual's `skeleton`, none while it is read: its host's cycles played
  /// on and mixed, or the bones it gave, else as `scene` asks. None where it already stands so.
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
          .map(|(clip, skeleton)| skeleton.pose_clip(&clip, AnimationClip::get_frame_time(scene.frame)))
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

  /// Whether it last stood as `scene` asks, its motion found then as `clip` is now.
  fn is_stood(&self, scene: &WorldModelPose, clip: Option<&AnimationClip>) -> bool {
    self
      .stood
      .as_ref()
      .is_some_and(|stood| stood.is_motion_found == clip.is_some() && stood.pose == *scene)
  }

  /// Finds the bones its host hides once its visual's skeleton is read, and returns whether it did.
  fn find_hidden_bones(&mut self, skeleton: Option<&Arc<AnimatedSkeleton>>) -> bool {
    let Some(skeleton) = skeleton.filter(|_| self.hidden_bones.is_none()) else {
      return false;
    };

    self.hidden_bones = Some(skeleton.list_hidden_bones(&self.bone_visibility));

    true
  }

  /// Plays the cycles its host named since the last pose, each from its start when its `play` differs from the one it
  /// last played under.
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
