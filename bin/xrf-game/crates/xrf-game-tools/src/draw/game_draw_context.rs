use std::time::Instant;

use xrf_collections::BTreeSet;
use xrf_game_loop::{GameLoop, LoopFrame};
use xrf_game_presentation::GameObjectVisuals;
use xrf_game_settings::GameSettings;
use xrf_game_state::{GameFrame, GameState};
use xrf_math::glam::Vec3;

use crate::devtools::game_panel_outline::GamePanelOutline;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// State the drawings read during one build.
pub(crate) struct GameDrawContext<'a> {
  /// Drawn kinds.
  pub(crate) kinds: &'a BTreeSet<GameDrawKind>,
  /// Debug view.
  pub(crate) debug_view: GameDebugView,
  /// Times the GPU was to be lost.
  pub(crate) gpu_losses: u32,
  /// Object an open panel outlines, if any.
  pub(crate) outline: Option<GamePanelOutline>,
  /// Running game loop; `None` without a game.
  pub(crate) game_loop: Option<&'a GameLoop<GameState>>,
  /// Latest loop frame; `None` before the first or without a game.
  pub(crate) latest: Option<&'a LoopFrame<GameFrame>>,
  /// Object visuals; `None` without a game.
  pub(crate) object_visuals: Option<&'a GameObjectVisuals>,
  /// Place the view is drawn from; `None` without a game or before the first frame.
  pub(crate) eye: Option<Vec3>,
  /// Whether the view follows the actor, which hides the actor marker.
  pub(crate) is_actor_view_target: bool,
  /// View settings.
  pub(crate) settings: &'a GameSettings,
  /// Time of the build.
  pub(crate) now: Instant,
}

impl GameDrawContext<'_> {
  /// Returns whether the outlined object is online and drawn at the latest tick, by its object visuals.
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
