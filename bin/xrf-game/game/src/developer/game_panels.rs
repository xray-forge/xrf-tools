use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;
use xrf_game_objects::ObjectId;

/// Which of the developer layer's panels the game holds open, and which object the inspector shows: set by the
/// console's `panel` and `inspect` commands, lent to each line as the settings are, and let go of as a window's close
/// button shuts one. Forgotten at exit.
#[derive(Debug, Default)]
pub(crate) struct GamePanels {
  open: BTreeSet<DeveloperPanelKind>,
  /// The object last asked to inspect, none before the first.
  inspected: Option<ObjectId>,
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

  /// The object the inspector shows, none before the first inspected; kept while the inspector is shut.
  pub(crate) fn get_inspected(&self) -> Option<ObjectId> {
    self.inspected
  }

  /// Shows object `id` in the inspector, opening it.
  pub(crate) fn inspect(&mut self, id: ObjectId) {
    self.inspected = Some(id);
    self.open(DeveloperPanelKind::Inspector);
  }
}
