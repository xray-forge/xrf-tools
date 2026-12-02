use std::collections::BTreeSet;
use std::time::Instant;

use xrf_game_loop::{GameLoop, LoopFrame};
use xrf_game_settings::GameSettings;

use crate::developer::game_panel_outline::GamePanelOutline;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::look::game_object_looks::GameObjectLooks;
use crate::state::game_frame::GameFrame;
use crate::state::game_state::GameState;

/// State lent to drawing for one build: drawn kinds, debug view, outlined object, running loop, latest frame and object
/// looks (absent without a game), whether the actor is followed, view settings and the clock.
pub(crate) struct GameDrawContext<'a> {
  /// Drawn kinds.
  pub kinds: &'a BTreeSet<GameDrawKind>,
  /// Debug view.
  pub debug_view: GameDebugView,
  /// Object an open panel outlines, if any.
  pub outline: Option<GamePanelOutline>,
  /// Running game loop; `None` without a game.
  pub game_loop: Option<&'a GameLoop<GameState>>,
  /// Latest loop frame; `None` before the first or without a game.
  pub latest: Option<&'a LoopFrame<GameFrame>>,
  /// Object looks; `None` without a game.
  pub looks: Option<&'a GameObjectLooks>,
  /// Whether the view follows the actor, hiding its marker.
  pub is_actor_followed: bool,
  /// View settings.
  pub settings: &'a GameSettings,
  /// Build clock.
  pub now: Instant,
}

impl GameDrawContext<'_> {
  /// Returns whether the outlined object is drawn at the latest tick: online, not held, and with a look.
  pub(crate) fn is_drawn(&self, outline: &GamePanelOutline) -> bool {
    let (Some(latest), Some(looks)) = (self.latest, self.looks) else {
      return false;
    };

    looks.get(outline.id).is_some()
      && latest
        .state
        .poses
        .binary_search_by_key(&outline.id, |pose| pose.id)
        .is_ok_and(|index| latest.state.poses[index].holder.is_none())
  }
}
