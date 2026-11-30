use xrf_game_developer::DeveloperPanel;

use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_outline::GamePanelOutline;

/// The game's side of one developer panel: it owns the panel's view, fills it from what a build lends while the panel
/// is open, lets go of what it reads while the panel is shut, and hands over what the panel asked of the game.
pub(crate) trait GamePanelSource {
  /// The panel's view, lent to the layer's build while it is open.
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel;

  /// Fills the view for the next build from `lent`, never waiting; called each build while the panel is open.
  fn fill(&mut self, lent: &GamePanelLent<'_>);

  /// Lets go of what it holds only while open; called each build while the panel is shut.
  fn shut(&mut self) {}

  /// What the panel asked of the game since the last take.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    Vec::new()
  }

  /// The object the panel outlines in the view as it was last filled, none while it is shut or outlines nothing.
  fn get_outline(&self) -> Option<GamePanelOutline> {
    None
  }
}
