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

/// What the drawing reads as the developer layer builds, lent for one build: the kinds drawn, the picture the view
/// shows, the object an open panel outlines, the running game's loop, latest frame and how its objects stand drawn
/// (none while no game runs), whether the view follows the actor, the settings the view is drawn with, and the build's
/// clock.
pub(crate) struct GameDrawLent<'a> {
  pub kinds: &'a BTreeSet<GameDrawKind>,
  pub debug_view: GameDebugView,
  pub outline: Option<GamePanelOutline>,
  pub game_loop: Option<&'a GameLoop<GameState>>,
  pub latest: Option<&'a LoopFrame<GameFrame>>,
  pub looks: Option<&'a GameObjectLooks>,
  pub is_actor_followed: bool,
  pub settings: &'a GameSettings,
  pub now: Instant,
}

impl GameDrawLent<'_> {
  /// Whether the object `outline` names is drawn at the latest tick: online, standing on its own rather than held, and
  /// with a look; not while no game runs.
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
