use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;

/// Which of the developer layer's panels the game holds open: set by the console's `panel` command, lent to each line
/// as the settings are, and let go of as a window's close button shuts one. Forgotten at exit.
#[derive(Debug, Default)]
pub(crate) struct GamePanels {
  open: BTreeSet<DeveloperPanelKind>,
}

impl GamePanels {
  pub(crate) fn get_open(&self) -> &BTreeSet<DeveloperPanelKind> {
    &self.open
  }

  pub(crate) fn is_open(&self, kind: DeveloperPanelKind) -> bool {
    self.open.contains(&kind)
  }

  /// Opens `kind`, open already or not.
  pub(crate) fn open(&mut self, kind: DeveloperPanelKind) {
    self.open.insert(kind);
  }

  /// Shuts `kind`, shut already or not.
  pub(crate) fn shut(&mut self, kind: DeveloperPanelKind) {
    self.open.remove(&kind);
  }

  /// Shuts each of `closed`, as their windows' close buttons did.
  pub(crate) fn close(&mut self, closed: impl IntoIterator<Item = DeveloperPanelKind>) {
    for kind in closed {
      self.shut(kind);
    }
  }
}
