/// Interface that takes the keyboard and mouse over the game, in the order Escape closes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverlayHold {
  /// Console drawer.
  Drawer,
  /// Tools mode: its menu bar and the panels' fields.
  Tools,
  /// Player's screen that takes clicks, such as the inventory window.
  Screen,
  /// Main menu.
  Menu,
}

impl OverlayHold {
  /// Every hold in the order Escape closes them, the front one first.
  pub const ORDER: [Self; 4] = [Self::Drawer, Self::Tools, Self::Screen, Self::Menu];

  /// Returns whether a left click on the view under this hold is kept for picking: only the drawer and tools mode.
  pub fn is_picking(self) -> bool {
    matches!(self, Self::Drawer | Self::Tools)
  }
}
