use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_renderer_contract::RenderViewportId;
use xrf_streaming::StreamingPriority;

use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::level::world_level::WorldLevel;
use crate::world_viewport::WorldViewport;

/// Level played for every viewport showing it, or kept resident without one: its streaming, poses and effects.
///
/// Viewports are in the order they started showing it; the first drives the simulation, with its camera as the actor. A
/// scene neither shown nor resident is released: kept for a later request by its key until the renderer evicts it.
pub(crate) struct WorldScene {
  pub level: WorldLevel,
  /// Key shared by every source of the same level; `None` when the scene is not shared.
  pub key: Option<String>,
  pub viewers: Vec<RenderViewportId>,
  /// Object provider that replaces the level's spawn, kept for level restarts.
  pub objects: Option<Arc<dyn WorldObjectProvider>>,
  /// Whether the host keeps the level loaded without a viewport ([`crate::World::load_level`]).
  pub is_resident: bool,
  /// Load priority while no viewport shows the scene ([`crate::World::set_level_priority`]).
  pub resident_priority: StreamingPriority,
}

impl WorldScene {
  /// Returns the current load priority: highest while shown, the host's own while resident, lowest once released.
  pub(crate) fn get_priority(&self) -> StreamingPriority {
    Self::choose_priority(&self.viewers, self.is_resident, self.resident_priority)
  }

  /// Returns the load priority of a scene shown by `viewers`, or kept resident at `resident` when `is_resident` is set.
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

  /// Returns whether the scene is neither shown nor resident.
  pub(crate) fn is_released(&self) -> bool {
    self.viewers.is_empty() && !self.is_resident
  }

  /// Applies the current load priority after the viewers or the host's priority changed.
  pub(crate) fn follow_priority(&self) {
    self.level.set_priority(self.get_priority());
  }

  /// Returns the viewport that drives the simulation, the first one showing the scene.
  pub(crate) fn get_driver(&self) -> Option<RenderViewportId> {
    self.viewers.first().copied()
  }

  /// Applies the driver's pose to the skinned objects.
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

  /// Reads `models` before the objects that use them arrive (`World::preload_models`).
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.level.preload_models(models);
  }

  /// Reads `lights` before the objects that give them arrive (`World::preload_lights`).
  pub(crate) fn preload_lights(&mut self, lights: &[WorldObjectLight]) {
    self.level.preload_lights(lights);
  }

  /// Reapplies the kept provider, if any, after the level restarted.
  pub(crate) fn follow_provider(&mut self) {
    if let Some(provider) = &self.objects {
      self.level.set_provider(Arc::clone(provider));
    }
  }
}
