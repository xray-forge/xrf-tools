use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_job::PoolOnceLock;
use xrf_model_definition::ModelDefinitions;
use xrf_visual::AnimationLibrary;

use crate::visuals::SpawnVisual;
use crate::visuals::clip_library_key::ClipLibraryKey;
use crate::visuals::read_cache::ReadCache;
use crate::visuals::spawn_visual_key::SpawnVisualKey;

/// Session cache of spawned visuals by name and posing motion; one visual posed by two motions is two entries.
#[derive(Default)]
pub struct SpawnVisuals {
  /// Definitions that names of visuals are looked up in, read with the first one.
  definitions: Arc<PoolOnceLock<ModelDefinitions>>,
  visuals: ReadCache<SpawnVisualKey, Arc<SpawnVisual>>,
  /// Clips that authored models share, or `None` for a file without any.
  pub(crate) libraries: ReadCache<ClipLibraryKey, Option<Arc<AnimationLibrary>>>,
}

impl SpawnVisuals {
  pub fn new() -> Self {
    Self::default()
  }

  /// Returns the definitions of models, read by `read` on first request.
  pub(crate) fn get_or_read_definitions(&self, read: impl FnOnce() -> ModelDefinitions + Send) -> &ModelDefinitions {
    self.definitions.get_or_init(read)
  }

  /// Returns the visual of `key` or the error of its read, or `None` when it is not read yet.
  pub(crate) fn find(&self, key: &SpawnVisualKey) -> Option<XrfResult<Arc<SpawnVisual>>> {
    self.visuals.find(key)
  }

  /// Returns the visual of `key`, read by `read` on first request; concurrent requests wait for that read.
  ///
  /// # Errors
  ///
  /// Returns the read error, repeated on later requests.
  pub(crate) fn get_or_read(
    &self,
    key: SpawnVisualKey,
    read: impl FnOnce() -> XrfResult<Arc<SpawnVisual>> + Send,
  ) -> XrfResult<Arc<SpawnVisual>> {
    self.visuals.get_or_read(key, read)
  }

  /// Returns a cache of the visuals read so far, which later reads into this one do not reach.
  pub fn to_detached(&self) -> Self {
    Self {
      definitions: if self.definitions.get().is_some() {
        Arc::clone(&self.definitions)
      } else {
        Arc::new(PoolOnceLock::new())
      },
      visuals: self.visuals.to_detached(),
      libraries: self.libraries.to_detached(),
    }
  }
}
