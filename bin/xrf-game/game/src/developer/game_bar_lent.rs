use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;
use xrf_game_loop::LoopPace;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::view::game_followed::GameFollowed;

/// What the tools bar's menus are filled from, lent for one fill: the panels held open, the kinds drawn into the view
/// and the picture it shows, how the running game's loop moves (none while no game runs), what the view follows, and
/// whether the window's own input plays.
#[derive(Clone, Copy)]
pub(crate) struct GameBarLent<'a> {
  /// The panels held open, marked in the Panels menu.
  pub open: &'a BTreeSet<DeveloperPanelKind>,
  /// The kinds drawn into the view, marked in the View menu.
  pub drawn: &'a BTreeSet<GameDrawKind>,
  /// The picture the view shows, marked in the View menu.
  pub debug_view: GameDebugView,
  /// How the running game's loop moves, which marks the Time menu's pause; none while no game runs.
  pub pace: Option<&'a LoopPace>,
  /// What the view follows, which marks the View menu's free camera.
  pub followed: &'a GameFollowed,
  /// Whether the window's own input plays, which marks the General menu's item.
  pub is_window_input: bool,
}
