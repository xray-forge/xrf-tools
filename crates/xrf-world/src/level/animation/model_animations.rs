use std::sync::Arc;

use xrf_streaming::LoadWorkers;
use xrf_visual::AnimatedSkeleton;

use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_slot::LoaderSlot;
use crate::level::loading::loader_slots::LoaderSlots;

/// What each skinned visual in a scene plays motions on, read once on a loader thread the first time an object of it
/// is posed, and kept while the scene stands.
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

  /// Takes in the skeletons read, those asked for ahead of any object posing included.
  pub(crate) fn take_read(&mut self) {
    self.skeletons.take_settled();
  }

  /// How many skeletons asked for are still being read.
  pub(crate) fn count_pending(&self) -> u32 {
    self.skeletons.count_pending()
  }

  /// The skeleton of `visual` once it is read, asking for it the first time; none while it is read or where it cannot
  /// be, which the caller poses the bind pose for.
  pub(crate) fn get(&mut self, source: &Arc<dyn WorldLevelSource>, visual: &str) -> Option<&Arc<AnimatedSkeleton>> {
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
