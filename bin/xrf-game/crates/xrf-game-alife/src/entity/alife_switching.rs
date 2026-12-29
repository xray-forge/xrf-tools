use serde::Serialize;
use xrf_game_definition::DefinitionChoice;
use xrf_game_objects::ObjectSwitching;

/// When A-Life has an entity online.
#[derive(Clone, Copy, Debug, Default, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlifeSwitching {
  /// Online near the player, offline far away.
  #[default]
  ByDistance,
  /// Online however far the player is.
  AlwaysOnline,
  /// Never online.
  AlwaysOffline,
  /// Online with its members, as a squad.
  Group,
}

impl From<AlifeSwitching> for ObjectSwitching {
  fn from(switching: AlifeSwitching) -> Self {
    match switching {
      AlifeSwitching::ByDistance => Self::ByDistance,
      AlifeSwitching::AlwaysOnline => Self::AlwaysOnline,
      AlifeSwitching::AlwaysOffline => Self::AlwaysOffline,
      AlifeSwitching::Group => Self::Group,
    }
  }
}
