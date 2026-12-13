use xrf_game_devtools::{DevtoolsMenuBar, DevtoolsPanel};
use xrf_game_overlay::OverlayBuild;
use xrf_game_ui::{UiMainMenu, UiSaves};

use crate::screen::game_player_overlay::GamePlayerOverlay;

/// What one overlay build shows: the host's own parts (`overlay`, its holds the game's, the drawer the overlay's own),
/// the readouts' lines, the open panels, the menu bar, the main menu and its saves window while they show, and the
/// player's screens.
pub(crate) struct GameOverlayBuild<'a> {
  pub overlay: OverlayBuild<'a>,
  /// Frame readout lines, top left.
  pub frame: &'a [String],
  /// Camera readout lines, bottom right.
  pub camera: &'a [String],
  /// Open panel views lent for the build; the game owns and fills each.
  pub panels: Vec<&'a mut dyn DevtoolsPanel>,
  /// Menu bar, shown in tools mode.
  pub menu_bar: Option<&'a mut DevtoolsMenuBar>,
  /// Main menu while it shows; tools mode hides it, so the level it covers can be looked at.
  pub main_menu: Option<&'a mut UiMainMenu>,
  /// The saves window shown in place of the main menu's buttons, which tools mode hides with the menu.
  pub saves: Option<&'a mut UiSaves>,
  /// The player's HUD and screens.
  pub player: Option<&'a mut GamePlayerOverlay>,
}

impl GameOverlayBuild<'_> {
  /// Creates a bare build over `view`: nothing lent, nothing holding.
  #[cfg(test)]
  pub(crate) fn over(view: xrf_game_overlay::OverlayView) -> Self {
    Self {
      overlay: OverlayBuild::over(view),
      frame: &[],
      camera: &[],
      panels: Vec::new(),
      menu_bar: None,
      main_menu: None,
      saves: None,
      player: None,
    }
  }
}
