use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_renderer_contract::{RenderSceneId, RenderViewportId};
use xrf_world::WorldSceneSource;

use crate::world::WorldState;

/// Latest show requested of each viewport.
///
/// A show that took longer to prepare never replaces a later one, and none reaches a detached viewport. A clone shares
/// the same state.
#[derive(Clone)]
pub struct ViewportShows {
  tickets: Arc<Mutex<HashMap<RenderViewportId, u64>>>,
  world: WorldState,
}

impl ViewportShows {
  /// Creates the shows of the viewports drawing `world`.
  pub fn new(world: WorldState) -> Self {
    Self {
      tickets: Arc::default(),
      world,
    }
  }

  /// Returns a ticket for the next show of a viewport, which invalidates every earlier ticket of that viewport.
  pub fn ask(&self, viewport: RenderViewportId) -> u64 {
    let mut tickets: MutexGuard<'_, HashMap<RenderViewportId, u64>> = self.lock();
    let ticket: &mut u64 = tickets.entry(viewport).or_default();

    *ticket += 1;
    *ticket
  }

  /// Shows a source in a viewport, or clears it for `None`, and returns the scene shown.
  ///
  /// Does nothing when a later ticket was issued or the viewport was detached.
  pub fn show(
    &self,
    viewport: RenderViewportId,
    ticket: u64,
    source: Option<Arc<dyn WorldSceneSource>>,
  ) -> Option<RenderSceneId> {
    let tickets: MutexGuard<'_, HashMap<RenderViewportId, u64>> = self.lock();

    if tickets.get(&viewport) == Some(&ticket) {
      self.world.lock().show_level(viewport, source)
    } else {
      log::info!("Native viewport {viewport} was asked to show something newer");

      None
    }
  }

  /// Shows a session's source as [`Self::show`] does, then forgets its scene if `is_open` says the session has closed.
  pub fn show_session(
    &self,
    viewport: RenderViewportId,
    ticket: u64,
    source: Option<Arc<dyn WorldSceneSource>>,
    is_open: impl FnOnce() -> bool,
  ) -> Option<RenderSceneId> {
    let key: Option<String> = source.as_ref().and_then(|source| source.get_scene_key());
    let scene: Option<RenderSceneId> = self.show(viewport, ticket, source);

    // Asked after the show, so a close at any moment is either seen here or finds the scene itself.
    if let Some(key) = key.filter(|_| !is_open()) {
      self.world.lock().forget_scene(&key);
    }

    scene
  }

  /// Forgets a detached viewport, so a pending show cannot make it again in the world.
  pub(crate) fn forget(&self, viewport: RenderViewportId) {
    self.lock().remove(&viewport);
  }

  fn lock(&self) -> MutexGuard<'_, HashMap<RenderViewportId, u64>> {
    self.tickets.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
