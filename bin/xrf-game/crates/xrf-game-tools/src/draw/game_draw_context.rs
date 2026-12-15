use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_loop::{GameLoop, LoopFrame};
use xrf_game_presentation::GameObjectVisuals;
use xrf_game_settings::GameSettings;
use xrf_game_state::{GameFrame, GameState};

use crate::devtools::game_panel_outline::GamePanelOutline;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// State lent to drawing for one build: drawn kinds, debug view, outlined object, running loop, latest frame and object
/// object visuals (absent without a game), whether the actor is the view target, view settings and the clock.
pub(crate) struct GameDrawContext<'a> {
  /// Drawn kinds.
  pub(crate) kinds: &'a BTreeSet<GameDrawKind>,
  /// Debug view.
  pub(crate) debug_view: GameDebugView,
  /// Object an open panel outlines, if any.
  pub(crate) outline: Option<GamePanelOutline>,
  /// Running game loop; `None` without a game.
  pub(crate) game_loop: Option<&'a GameLoop<GameState>>,
  /// Latest loop frame; `None` before the first or without a game.
  pub(crate) latest: Option<&'a LoopFrame<GameFrame>>,
  /// Object visuals; `None` without a game.
  pub(crate) object_visuals: Option<&'a GameObjectVisuals>,
  /// Whether the view follows the actor, hiding its marker.
  pub(crate) is_actor_view_target: bool,
  /// View settings.
  pub(crate) settings: &'a GameSettings,
  /// Build clock.
  pub(crate) now: Instant,
}

impl GameDrawContext<'_> {
  /// Returns whether the outlined object is drawn at the latest tick: online and drawn as its object visuals say.
  pub(crate) fn is_drawn(&self, outline: &GamePanelOutline) -> bool {
    let (Some(latest), Some(object_visuals)) = (self.latest, self.object_visuals) else {
      return false;
    };

    latest
      .state
      .poses
      .binary_search_by_key(&outline.id, |pose| pose.id)
      .is_ok_and(|index| {
        object_visuals
          .get_mobility(&latest.state.poses[index], latest.state.player)
          .is_some()
      })
  }
}
