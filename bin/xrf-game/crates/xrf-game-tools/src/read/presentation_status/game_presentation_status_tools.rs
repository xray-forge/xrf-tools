use xrf_collections::BTreeSet;
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_objects::ObjectId;
use xrf_game_server::GameObjectReference;

use crate::devtools::game_panels::GamePanels;

/// Developer tools as the screen shows them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GamePresentationStatusTools {
  /// Whether tools mode is on.
  pub(crate) is_on: bool,
  /// Open panels.
  pub(crate) panels: BTreeSet<DevtoolsPanelKind>,
  /// Object the open inspector shows and the view outlines; `None` while the inspector is shut or empty.
  pub(crate) inspected: Option<ObjectId>,
  /// Whether the console drawer is open.
  pub(crate) is_drawer_open: bool,
}

impl GamePresentationStatusTools {
  /// Creates the tools' state from `panels`.
  pub(crate) fn of(panels: &GamePanels) -> Self {
    Self {
      is_on: panels.is_tools(),
      panels: panels.get_open().clone(),
      inspected: panels
        .get_inspected()
        .filter(|_| panels.is_open(DevtoolsPanelKind::Inspector))
        .and_then(|target| match target {
          GameObjectReference::Id(id) => Some(*id),
          GameObjectReference::Slot(_) | GameObjectReference::Name(_) => None,
        }),
      is_drawer_open: panels.is_drawer_open(),
    }
  }
}
