use serde::{Deserialize, Serialize};

use crate::data::alife::inherited::clear_sky::actor::minigame::clear_sky_crow_killer::ClearSkyCrowKiller;
use crate::data::alife::inherited::clear_sky::actor::minigame::clear_sky_shooting::ClearSkyShooting;

/// Game of a Clear Sky minigame, selected by the profile name saved before its state. `CMinigames:load` creates only
/// these two, so any other profile is refused.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ClearSkyMinigameGame {
  CrowKiller(ClearSkyCrowKiller),
  Shooting(ClearSkyShooting),
}

impl ClearSkyMinigameGame {
  /// Returns the profile name the minigames manager saves for the game.
  pub fn get_profile(&self) -> &'static str {
    match self {
      Self::CrowKiller(_) => ClearSkyCrowKiller::PROFILE,
      Self::Shooting(_) => ClearSkyShooting::PROFILE,
    }
  }
}
