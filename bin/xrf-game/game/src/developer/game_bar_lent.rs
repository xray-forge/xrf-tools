use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;
use xrf_game_loop::LoopPace;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::view::game_followed::GameFollowed;

/// What the tools bar's menus are filled from, lent for one fill: the panels held open, the kinds drawn into the view
/// and the picture it shows, how the running game's loop moves (none while no game runs), what the view follows, and
/// whether the window's own input plays.
pub(crate) struct GameBarLent<'a> {
  pub open: &'a BTreeSet<DeveloperPanelKind>,
  pub drawn: &'a BTreeSet<GameDrawKind>,
  pub debug_view: GameDebugView,
  pub pace: Option<&'a LoopPace>,
  pub followed: &'a GameFollowed,
  pub is_window_input: bool,
}
