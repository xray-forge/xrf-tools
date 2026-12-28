use std::time::Duration;

use xray_spawn::SpawnId;
use xrf_collections::HashMap;

use crate::level::effects::campfire::Campfire;
use crate::level::effects::campfire_frame::CampfireFrame;
use crate::level::effects::campfire_state::CampfireState;

/// Campfires of a level by their spawn id, all switched together by the view's toggle.
///
/// A campfire takes the toggle's current state when first requested, and turns on every change, even while its
/// particles and light are not drawn.
pub(crate) struct LevelCampfires {
  campfires: HashMap<SpawnId, Campfire>,
  state: CampfireState,
  /// Engine's clock at this frame, which times every turn.
  now: Duration,
}

impl Default for LevelCampfires {
  fn default() -> Self {
    Self::new()
  }
}

impl LevelCampfires {
  pub(crate) fn new() -> Self {
    Self {
      campfires: HashMap::new(),
      // A campfire spawns lit, `m_turned_on`.
      state: CampfireState::Lit,
      now: Duration::ZERO,
    }
  }

  /// Advances to `now` on the engine's clock: turns every campfire when `state` changes, and ends finished turns.
  pub(crate) fn prepare(&mut self, state: CampfireState, now: Duration) {
    self.now = now;

    if state != self.state {
      self.state = state;

      for campfire in self.campfires.values_mut() {
        campfire.turn(state, now);
      }
    }

    for campfire in self.campfires.values_mut() {
      campfire.settle(now);
    }
  }

  /// Returns the campfire of a spawned object, created in the current state on first request.
  pub(crate) fn get(&mut self, id: SpawnId) -> &Campfire {
    let state: CampfireState = self.state;

    self.campfires.entry(id).or_insert_with(|| Campfire::new(state))
  }

  /// Returns the state of a campfire this frame.
  pub(crate) fn get_frame(&mut self, id: SpawnId) -> CampfireFrame {
    let now: Duration = self.now;

    self.get(id).get_frame(now)
  }

  /// Returns the share of a campfire's idle light that shows this frame.
  pub(crate) fn get_light_share(&mut self, id: SpawnId) -> f32 {
    let now: Duration = self.now;

    self.get(id).get_light_share(now)
  }
}
