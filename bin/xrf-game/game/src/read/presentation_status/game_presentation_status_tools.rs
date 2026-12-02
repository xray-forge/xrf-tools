use std::collections::BTreeSet;

use xrf_game_developer::DeveloperPanelKind;
use xrf_game_objects::ObjectId;

use crate::developer::game_panels::GamePanels;

/// The developer's tools as the screen shows them: whether tools mode is on, the panels open, the object inspected and
/// whether the console's drawer is open.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GamePresentationStatusTools {
  /// Whether tools mode is on.
  pub is_on: bool,
  /// The panels held open.
  pub panels: BTreeSet<DeveloperPanelKind>,
  /// The object the open inspector shows, none while it is shut or shows none: what the outline marks in the view.
  pub inspected: Option<ObjectId>,
  /// Whether the console's drawer is open.
  pub is_drawer_open: bool,
}

impl GamePresentationStatusTools {
  /// The tools as `panels` hold them.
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
