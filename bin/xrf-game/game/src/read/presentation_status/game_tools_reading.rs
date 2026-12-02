use serde::Serialize;
use xrf_game_developer::DeveloperPanelKind;
use xrf_game_objects::ObjectId;

use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;

/// The developer's tools as an agent reads them: whether tools mode is on, the open panels by the names `panel` takes,
/// the id of the object the open inspector shows, and whether the console's drawer is open.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameToolsReading {
  /// Whether tools mode is on.
  pub is_on: bool,
  /// The panels open, by the names `panel` takes; empty while none is.
  pub panels: Vec<&'static str>,
  /// The id of the object the open inspector shows, as `inspect` takes it; null while it is shut or shows none.
  pub inspected_id: Option<u64>,
  /// Whether the console's drawer is open.
  pub is_drawer_open: bool,
}

impl GameToolsReading {
  /// The reading of `tools`.
  pub(crate) fn of(tools: &GamePresentationStatusTools) -> Self {
    Self {
      is_on: tools.is_on,
      panels: tools
        .panels
        .iter()
        .map(|kind| DeveloperPanelKind::get_name(*kind))
        .collect(),
      inspected_id: tools.inspected.map(ObjectId::get_raw),
      is_drawer_open: tools.is_drawer_open,
    }
  }
}
