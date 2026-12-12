use crate::input::overlay_hold::OverlayHold;

/// What holds the keyboard and mouse at one moment, read from whoever owns each hold each time the host asks, never
/// kept by the host: the drawer is the tools', tools mode and the main menu the game's, a screen the running game's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayHolds {
  pub is_drawer: bool,
  pub is_tools: bool,
  pub is_screen: bool,
  pub is_menu: bool,
}

impl OverlayHolds {
  /// Returns whether `hold` holds input.
  pub fn has(self, hold: OverlayHold) -> bool {
    match hold {
      OverlayHold::Drawer => self.is_drawer,
      OverlayHold::Tools => self.is_tools,
      OverlayHold::Screen => self.is_screen,
      OverlayHold::Menu => self.is_menu,
    }
  }

  /// Returns the hold in front, which keys reach and Escape closes; `None` when the game has input.
  pub fn get_front(self) -> Option<OverlayHold> {
    OverlayHold::ORDER.into_iter().find(|hold| self.has(*hold))
  }

  /// Returns whether anything holds input.
  pub fn is_any(self) -> bool {
    self.get_front().is_some()
  }

  /// Returns whether a left click on the view is kept for the game to pick by (`OverlayHold::is_picking`).
  pub fn is_picking(self) -> bool {
    OverlayHold::ORDER
      .into_iter()
      .any(|hold| self.has(hold) && hold.is_picking())
  }
}
