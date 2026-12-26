use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::locomotion::locomotion_settings::LocomotionSettings;

/// What the navigation systems read and no step writes, read once at the game's start and kept in its static data:
/// creatures' walking speeds and turn rates. The spawn's patrols and game graph are the game's, lent to the
/// patrol contexts.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct NavigationConfig {
  /// How creatures move, by section; one of none is not walked.
  pub locomotion: Arc<BTreeMap<String, LocomotionSettings>>,
}
