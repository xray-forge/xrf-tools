use xrf_game_devtools::DevtoolsPanel;

use crate::tools::devtools::game_panel_ask::GamePanelAsk;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_outline::GamePanelOutline;

/// Game side of one developer panel: owns its view, fills it while open, releases reads while shut, and hands over its
/// asks.
pub(crate) trait GamePanelSource {
  /// Lends the view to an open panel's build.
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel;

  /// Fills the view from `lent` without waiting; called each build while open.
  fn fill(&mut self, context: &GamePanelContext<'_>);

  /// Releases what it holds only while open; called each build while shut.
  fn shut(&mut self) {}

  /// Takes asks since the last take.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    Vec::new()
  }

  /// Returns the outlined object at the last fill; `None` while shut or outlining nothing.
  fn get_outline(&self) -> Option<GamePanelOutline> {
    None
  }
}
