use std::collections::HashMap;
use std::sync::Arc;

use xrf_renderer::RenderViewportId;

use crate::host::object::world_object_feed::WorldObjectFeed;
use crate::level::world_level::WorldLevel;
use crate::world_viewport::WorldViewport;

/// A level as the world plays it for every viewport showing it: its streaming, posing and effects, the key sources of
/// the same level share, the viewports showing it in the order they began to, the first driving what it simulates by
/// its camera as the game's one actor would, and the host's feed its objects stand from, if one stands them.
pub(crate) struct WorldScene {
  pub level: WorldLevel,
  /// What another source of the same level names, none for one no other shares.
  pub key: Option<String>,
  pub viewers: Vec<RenderViewportId>,
  /// Where its objects come from in place of the level's spawn, kept so a level started again stands them too.
  pub objects: Option<Arc<dyn WorldObjectFeed>>,
}

impl WorldScene {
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

  /// Stands its objects from `feed` from the next frame on, and again whenever its level starts over.
  pub(crate) fn feed(&mut self, feed: Arc<dyn WorldObjectFeed>) {
    self.level.feed(Arc::clone(&feed));
    self.objects = Some(feed);
  }

  /// Stands its objects from the feed it keeps, if it keeps one: after its level started over.
  pub(crate) fn follow_feed(&mut self) {
    if let Some(feed) = &self.objects {
      self.level.feed(Arc::clone(feed));
    }
  }
}
