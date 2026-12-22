use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_renderer_contract::RenderViewportId;
use xrf_streaming::StreamingPriority;

use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::level::world_level::WorldLevel;
use crate::world_viewport::WorldViewport;

/// Level played for every viewport showing it, or kept resident with none: streaming, posing and effects. Holds the
/// source key, viewports in start order (the first drives simulation with its camera as the actor), and the host's
/// object provider, if any. One neither shown nor kept is released: kept for a level asked again by its key until the
/// renderer evicts it to keep its streaming pools.
pub(crate) struct WorldScene {
  pub level: WorldLevel,
  /// What another source of the same level names, none for one no other shares.
  pub key: Option<String>,
  pub viewers: Vec<RenderViewportId>,
  /// Object provider replacing the level's spawn, kept so a restarted level uses it too.
  pub objects: Option<Arc<dyn WorldObjectProvider>>,
  /// Whether the host keeps it loaded with no viewport showing it ([`crate::World::load_level`]): it then streams on,
  /// nothing in it playing, rather than going with its last viewer.
  pub is_resident: bool,
  /// How soon its loads run while no viewport shows it ([`crate::World::set_level_priority`]); a level shown streams at
  /// the highest.
  pub resident_priority: StreamingPriority,
}

impl WorldScene {
  /// How soon its loads run now: the highest while a viewport shows it, what its host set while kept loaded, and the
  /// lowest once released.
  pub(crate) fn get_priority(&self) -> StreamingPriority {
    Self::choose_priority(&self.viewers, self.is_resident, self.resident_priority)
  }

  /// How soon a scene runs its loads, shown by `viewers`, kept loaded where `is_resident` at `resident`.
  pub(crate) fn choose_priority(
    viewers: &[RenderViewportId],
    is_resident: bool,
    resident: StreamingPriority,
  ) -> StreamingPriority {
    if !viewers.is_empty() {
      StreamingPriority::Highest
    } else if is_resident {
      resident
    } else {
      StreamingPriority::Lowest
    }
  }

  /// Whether it is neither shown nor kept loaded, kept only for a level asked again.
  pub(crate) fn is_released(&self) -> bool {
    self.viewers.is_empty() && !self.is_resident
  }

  /// Runs its loads at its priority now, after its viewers or its host's priority changed.
  pub(crate) fn follow_priority(&self) {
    self.level.set_priority(self.get_priority());
  }

  /// The viewport driving what it simulates: the first still showing it.
  pub(crate) fn get_driver(&self) -> Option<RenderViewportId> {
    self.viewers.first().copied()
  }

  /// Stands its skinned objects as its driver asks, as every other choice of a viewport reaches a shared scene.
  pub(crate) fn follow_driver(&mut self, viewports: &HashMap<RenderViewportId, WorldViewport>) {
    if let Some(driving) = self.get_driver().and_then(|driver| viewports.get(&driver)) {
      self.level.set_pose(&driving.pose);
    }
  }

  /// Places objects from `provider` from the next frame and after each level restart.
  pub(crate) fn set_provider(&mut self, provider: Arc<dyn WorldObjectProvider>) {
    self.level.set_provider(Arc::clone(&provider));
    self.objects = Some(provider);
  }

  /// Reads `models` ahead of the objects that will stand as them (`World::preload_models`).
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.level.preload_models(models);
  }

  /// Reapplies the kept provider, if any, after the level restarted.
  pub(crate) fn follow_provider(&mut self) {
    if let Some(provider) = &self.objects {
      self.level.set_provider(Arc::clone(provider));
    }
  }
}
