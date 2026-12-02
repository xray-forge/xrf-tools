use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;
use xrf_game_loop::LoopPace;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::view::game_followed::GameFollowed;

/// State lent for one bar fill: open panels, drawn kinds, debug view, loop pace, view target and window input.
#[derive(Clone, Copy)]
pub(crate) struct GameBarContext<'a> {
  /// Open panels, checked in Panels.
  pub open: &'a BTreeSet<DeveloperPanelKind>,
  /// Drawn kinds, checked in View.
  pub drawn: &'a BTreeSet<GameDrawKind>,
  /// Debug view, checked in View.
  pub debug_view: GameDebugView,
  /// Loop pace, checking Time's pause; `None` without a game.
  pub pace: Option<&'a LoopPace>,
  /// View target, checking View's free camera.
  pub followed: &'a GameFollowed,
  /// Whether window input plays, checking General's item.
  pub is_window_input: bool,
}
