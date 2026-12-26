use xrf_collections::BTreeSet;
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_loop::LoopPace;
use xrf_game_presentation::GameViewTarget;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// State one fill of the menu bar reads.
#[derive(Clone, Copy)]
pub(crate) struct GameMenuBarContext<'a> {
  /// Open panels, checked in Panels.
  pub(crate) open: &'a BTreeSet<DevtoolsPanelKind>,
  /// Drawn kinds, checked in View.
  pub(crate) drawn: &'a BTreeSet<GameDrawKind>,
  /// Debug view, checked in View.
  pub(crate) debug_view: GameDebugView,
  /// Loop pace, for the pause check in Time; `None` without a game.
  pub(crate) pace: Option<&'a LoopPace>,
  /// View target, for the free camera check in View.
  pub(crate) view_target: &'a GameViewTarget,
  /// Whether window input plays, checked in General.
  pub(crate) is_window_input: bool,
}
