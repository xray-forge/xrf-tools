use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;
use xrf_game_objects::ObjectId;

use crate::developer::game_panels::GamePanels;

/// Developer tools as the screen shows them: tools mode, open panels, inspected object and console drawer.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GamePresentationStatusTools {
  /// Whether tools mode is on.
  pub is_on: bool,
  /// Open panels.
  pub panels: BTreeSet<DeveloperPanelKind>,
  /// Object the open inspector shows and the view outlines; `None` while it is closed or empty.
  pub inspected: Option<ObjectId>,
  /// Whether the console drawer is open.
  pub is_drawer_open: bool,
}

impl GamePresentationStatusTools {
  /// Reads the tools state from `panels`.
  pub(crate) fn read(panels: &GamePanels) -> Self {
    Self {
      is_on: panels.is_tools(),
      panels: panels.get_open().clone(),
      inspected: panels
        .get_inspected()
        .filter(|_| panels.is_open(DeveloperPanelKind::Inspector)),
      is_drawer_open: panels.is_drawer_open(),
    }
  }
}
