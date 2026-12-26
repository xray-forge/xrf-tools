use xrf_game_devtools::DevtoolsPanel;

use crate::devtools::game_panel_ask::GamePanelAsk;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_outline::GamePanelOutline;

/// Game side of one developer panel, which owns the panel's view.
pub(crate) trait GamePanelSource {
  /// Returns the view for an open panel's build.
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel;

  /// Fills the view from `context` without waiting; called each build while open.
  fn fill(&mut self, context: &GamePanelContext<'_>);

  /// Releases what is held only while open; called each build while shut.
  fn shut(&mut self) {}

  /// Takes the requests made since the last call.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    Vec::new()
  }

  /// Returns the object outlined at the last fill, or `None` while shut or without an outline.
  fn get_outline(&self) -> Option<GamePanelOutline> {
    None
  }
}
