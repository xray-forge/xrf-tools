/// What can hold the keyboard and mouse over the game, in the order Escape closes them: the first one open closes
/// first, so a drawer typed into over a screen shuts before the screen, and the main menu goes last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverlayHold {
  /// The console drawer.
  Drawer,
  /// Tools mode: its menu bar, and the panels' fields.
  Tools,
  /// A player's screen taking clicks, such as the inventory window.
  Screen,
  /// The main menu.
  Menu,
}

impl OverlayHold {
  /// Every hold, front first, as Escape closes them.
  pub const ORDER: [Self; 4] = [Self::Drawer, Self::Tools, Self::Screen, Self::Menu];

  /// Returns whether a left click on the view under this hold is kept for the game to pick by: the developer's holds
  /// alone, never a player's screen or the menu.
  pub fn is_picking(self) -> bool {
    matches!(self, Self::Drawer | Self::Tools)
  }
}
