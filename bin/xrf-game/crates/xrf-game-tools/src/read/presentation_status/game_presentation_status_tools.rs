use std::collections::BTreeSet;

use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_objects::ObjectId;
use xrf_game_presentation::GameExtensions;

use crate::devtools::game_panels::GamePanels;

/// Developer tools as the screen shows them: tools mode, open panels, inspected object and console drawer.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GamePresentationStatusTools {
  /// Whether tools mode is on.
  pub(crate) is_on: bool,
  /// Open panels.
  pub(crate) panels: BTreeSet<DevtoolsPanelKind>,
  /// Object the open inspector shows and the view outlines; `None` while it is closed or empty.
  pub(crate) inspected: Option<ObjectId>,
  /// Whether the console drawer is open.
  pub(crate) is_drawer_open: bool,
}

impl GamePresentationStatusTools {
  /// Reads the tools state from the open panels among `extensions`; tools off and nothing open in a game assembled
  /// without them.
  pub(crate) fn read(extensions: &GameExtensions) -> Self {
    extensions.get::<GamePanels>().map(Self::of).unwrap_or_default()
  }

  /// Returns the tools state `panels` hold.
  pub(crate) fn of(panels: &GamePanels) -> Self {
    Self {
      is_on: panels.is_tools(),
      panels: panels.get_open().clone(),
      inspected: panels
        .get_inspected()
        .filter(|_| panels.is_open(DevtoolsPanelKind::Inspector)),
      is_drawer_open: panels.is_drawer_open(),
    }
  }
}
