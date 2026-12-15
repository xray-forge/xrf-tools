use serde::Serialize;
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_objects::ObjectId;

use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;

/// Developer tools as agents read them: tools mode, open panels by `panel` name, inspected object id and console
/// drawer.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameToolsReading {
  /// Whether tools mode is on.
  pub(crate) is_on: bool,
  /// Open panels by `panel` name; empty when none.
  pub(crate) panels: Vec<&'static str>,
  /// Id of the object the open inspector shows, as `inspect` takes it; null while it is closed or empty.
  pub(crate) inspected_id: Option<u64>,
  /// Whether the console drawer is open.
  pub(crate) is_drawer_open: bool,
}

impl GameToolsReading {
  /// Creates the reading of `tools`.
  pub(crate) fn of(tools: &GamePresentationStatusTools) -> Self {
    Self {
      is_on: tools.is_on,
      panels: tools
        .panels
        .iter()
        .map(|kind| DevtoolsPanelKind::get_name(*kind))
        .collect(),
      inspected_id: tools.inspected.map(ObjectId::get_raw),
      is_drawer_open: tools.is_drawer_open,
    }
  }
}
