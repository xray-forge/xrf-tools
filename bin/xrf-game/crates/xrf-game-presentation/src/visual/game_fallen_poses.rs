use std::iter;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::EngineSpace;
use xrf_world::{WorldHostPose, WorldObjectKey};

/// Bones the game last gave for one creature, and the pose drawn from them.
struct FallenPose {
  source: Arc<[Mat4]>,
  /// Transform of the creature they were computed for.
  transform: Mat4,
  bones: Arc<[Mat4]>,
}

/// Drawn bones of creatures off their feet, blended between two ticks in the creature's space.
///
/// A creature that lies still reuses its last pose, so it costs a frame nothing.
#[derive(Default)]
pub(crate) struct GameFallenPoses {
  drawn: HashMap<WorldObjectKey, FallenPose>,
  /// Poses of the frame being read, swapped with [`Self::drawn`] at its end.
  next: HashMap<WorldObjectKey, FallenPose>,
}

impl GameFallenPoses {
  /// Returns the pose of object `key`, placed by `transform` in renderer space.
  ///
  /// Its bones are blended from `before` to `latest` by `alpha`; without `before` they are `latest`.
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
        // A bone turns too little in a tick for blending matrices to show.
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

  /// Ends a frame's read, forgetting creatures it did not draw.
  pub(crate) fn finish(&mut self) {
    std::mem::swap(&mut self.drawn, &mut self.next);
    self.next.clear();
  }
}
