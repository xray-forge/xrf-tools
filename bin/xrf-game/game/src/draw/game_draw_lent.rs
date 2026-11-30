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
  /// The kinds drawn into the view.
  pub kinds: &'a BTreeSet<GameDrawKind>,
  /// The picture the view shows.
  pub debug_view: GameDebugView,
  /// The object an open panel outlines, none where no panel outlines one.
  pub outline: Option<GamePanelOutline>,
  /// The running game's loop, which the drawings read; none while no game runs.
  pub game_loop: Option<&'a GameLoop<GameState>>,
  /// The loop's latest frame; none before its first or while no game runs.
  pub latest: Option<&'a LoopFrame<GameFrame>>,
  /// How the running game's objects are drawn; none while no game runs.
  pub looks: Option<&'a GameObjectLooks>,
  /// Whether the view follows the actor, so its marker is not drawn.
  pub is_actor_followed: bool,
  /// The settings the view is drawn with.
  pub settings: &'a GameSettings,
  /// The build's clock.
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
