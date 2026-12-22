use std::iter;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::EngineSpace;
use xrf_world::{WorldHostPose, WorldObjectKey};

/// The bones the game last gave of one creature and what they were drawn as.
struct FallenPose {
  source: Arc<[Mat4]>,
  /// Where the creature stood them from.
  transform: Mat4,
  bones: Arc<[Mat4]>,
}

/// Bones of the creatures off their feet as the world draws them: blended between two ticks as the creature itself is,
/// in its space. One that lies is drawn by the bones it was before, so a field of the dead costs a frame nothing.
#[derive(Default)]
pub(crate) struct GameFallenPoses {
  drawn: HashMap<WorldObjectKey, FallenPose>,
  /// Those standing by a frame, swapped with [`Self::drawn`] once it is read.
  next: HashMap<WorldObjectKey, FallenPose>,
}

impl GameFallenPoses {
  /// Returns the pose of object `key`, drawn where `transform` stands it in renderer space, whose bones went from
  /// `before` to `latest` over the tick it is drawn `alpha` into; `before` is `None` for one drawn as `latest` alone.
  pub(crate) fn draw(
    &mut self,
    key: WorldObjectKey,
    transform: Mat4,
    before: Option<&Arc<[Mat4]>>,
    latest: &Arc<[Mat4]>,
    alpha: f32,
  ) -> WorldHostPose {
    let moving: Option<&Arc<[Mat4]>> =
      before.filter(|before| before.len() == latest.len() && !Arc::ptr_eq(before, latest));
    let kept: Option<Arc<[Mat4]>> = self
      .drawn
      .get(&key)
      .filter(|pose| moving.is_none() && Arc::ptr_eq(&pose.source, latest) && pose.transform == transform)
      .map(|pose| Arc::clone(&pose.bones));
    let bones: Arc<[Mat4]> = kept.unwrap_or_else(|| {
      let inverse: Mat4 = transform.inverse();
      let draw = |bone: Mat4| inverse * EngineSpace::mirror_transform(bone);

      match moving {
        // A tick turns a bone too little for the blend of its matrices to show.
        Some(before) => iter::zip(before.iter(), latest.iter())
          .map(|(from, to)| draw(*from + (*to - *from) * alpha))
          .collect(),
        None => latest.iter().copied().map(draw).collect(),
      }
    });

    self.next.insert(
      key,
      FallenPose {
        source: Arc::clone(latest),
        transform,
        bones: Arc::clone(&bones),
      },
    );

    WorldHostPose { key, bones }
  }

  /// Ends a frame's read, forgetting those it did not draw.
  pub(crate) fn finish(&mut self) {
    std::mem::swap(&mut self.drawn, &mut self.next);
    self.next.clear();
  }
}
