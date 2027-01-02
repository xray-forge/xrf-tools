use std::sync::Arc;

use xrf_streaming::LoadWorkers;
use xrf_visual::AnimatedSkeleton;

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::loading::loader_slot::LoaderSlot;
use crate::level::loading::loader_slots::LoaderSlots;

/// Skeletons and motions of the skinned visuals in a scene, each read once on a loader thread when an object of it is
/// first posed, and kept while the scene exists.
pub(crate) struct ModelAnimations {
  skeletons: LoaderSlots<Arc<AnimatedSkeleton>>,
  workers: LoadWorkers,
}

impl ModelAnimations {
  pub(crate) fn new(workers: &LoadWorkers) -> Self {
    Self {
      skeletons: LoaderSlots::default(),
      workers: workers.clone(),
    }
  }

  /// Takes in the skeletons read, including preloaded ones.
  pub(crate) fn take_read(&mut self) {
    self.skeletons.take_settled();
  }

  /// Counts the requested skeletons still being read.
  pub(crate) fn count_pending(&self) -> u32 {
    self.skeletons.count_pending()
  }

  /// Returns whether the skeleton of `visual` was requested and is still being read.
  pub(crate) fn is_pending(&self, visual: &str) -> bool {
    self.skeletons.is_pending(visual)
  }

  /// Returns the skeleton of `visual`, requesting it on the first call; `None` while it is read or if it cannot be.
  pub(crate) fn get(&mut self, source: &Arc<dyn WorldSceneSource>, visual: &str) -> Option<&Arc<AnimatedSkeleton>> {
    let workers: &LoadWorkers = &self.workers;

    self.skeletons.get(visual, || {
      let (source, visual) = (Arc::clone(source), visual.to_owned());

      LoaderSlot::spawn(
        workers,
        "animations",
        &source.launch_inputs(workers, WorldLevelRead::Animations),
        move || {
          source
            .read_animations(&visual)
            .inspect_err(|error| log::warn!("Visual '{visual}' cannot be animated: {error}"))
            .ok()
        },
      )
    })
  }
}
