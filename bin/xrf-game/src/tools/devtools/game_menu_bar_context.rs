use std::collections::BTreeSet;

use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_loop::LoopPace;

use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;
use crate::view::game_view_target::GameViewTarget;

/// State lent for one menu bar fill: open panels, drawn kinds, debug view, loop pace, view target and window input.
#[derive(Clone, Copy)]
pub(crate) struct GameMenuBarContext<'a> {
  /// Open panels, checked in Panels.
  pub open: &'a BTreeSet<DevtoolsPanelKind>,
  /// Drawn kinds, checked in View.
  pub drawn: &'a BTreeSet<GameDrawKind>,
  /// Debug view, checked in View.
  pub debug_view: GameDebugView,
  /// Loop pace, checking Time's pause; `None` without a game.
  pub pace: Option<&'a LoopPace>,
  /// View target, checking View's free camera.
  pub view_target: &'a GameViewTarget,
  /// Whether window input plays, checking General's item.
  pub is_window_input: bool,
}
