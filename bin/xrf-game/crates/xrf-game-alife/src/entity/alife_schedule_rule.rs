use serde::Serialize;
use xrf_game_definition::DefinitionChoice;
use xrf_game_objects::ObjectScheduleKind;

/// Rule by which A-Life updates an entity offline.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AlifeScheduleRule {
  /// Updated while alive, as a stalker or a monster.
  Creature,
  /// Always updated, as a smart terrain.
  SmartTerrain,
  /// Updated in place of its members, as a squad.
  Group,
}

impl From<AlifeScheduleRule> for ObjectScheduleKind {
  fn from(rule: AlifeScheduleRule) -> Self {
    match rule {
      AlifeScheduleRule::Creature => Self::Creature,
      AlifeScheduleRule::SmartTerrain => Self::SmartTerrain,
      AlifeScheduleRule::Group => Self::Group,
    }
  }
}
