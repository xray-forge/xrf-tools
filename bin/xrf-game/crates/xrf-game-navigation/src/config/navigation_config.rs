use std::sync::Arc;

use serde::Serialize;

use crate::locomotion::locomotion_config::LocomotionConfig;

/// What the navigation systems read and no step writes, read once at the game's start and kept in its static data:
/// the creature sections' walking speeds and turn rates. The spawn's patrols and game graph are the game's, lent to the
/// patrol contexts.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct NavigationConfig {
  /// Each creature section's walking and running speeds and rotation rate.
  pub locomotion: Arc<LocomotionConfig>,
}
