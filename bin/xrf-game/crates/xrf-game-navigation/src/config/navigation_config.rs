use std::sync::Arc;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_objects::EntityName;

use crate::locomotion::locomotion_settings::LocomotionSettings;

/// Settings of the navigation systems, read once at the game's start and kept in its static data.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct NavigationConfig {
  /// Movement settings of creatures by entity. A creature without them neither walks nor turns.
  pub locomotion: Arc<BTreeMap<EntityName, LocomotionSettings>>,
}
