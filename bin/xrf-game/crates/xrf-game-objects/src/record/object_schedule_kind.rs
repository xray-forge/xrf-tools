use xray_spawn::AlifeClass;
use xrf_game_serialization::StateSerialize;

/// Kind of an object updated offline, which decides when it needs updates (`need_update`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub enum ObjectScheduleKind {
  /// Stalker or monster (`CSE_ALifeMonsterAbstract`): updated while offline, alive and directly controlled.
  #[state(tag = 0)]
  Creature,
  /// Smart terrain or Clear Sky faction (`CSE_ALifeSmartZone`): updated while offline and directly controlled.
  #[state(tag = 1)]
  SmartZone,
  /// Squad (`CSE_ALifeOnlineOfflineGroup`): updated while offline, in place of its members.
  #[state(tag = 2)]
  Group,
}

impl ObjectScheduleKind {
  /// Returns the kind for `class`, or `None` for a class never updated offline: the actor, crows, phantoms, items,
  /// zones and physical objects.
  pub fn of_class(class: AlifeClass) -> Option<Self> {
    match class {
      AlifeClass::SeStalker | AlifeClass::SeMonster | AlifeClass::ClearSkySeStalker | AlifeClass::ClearSkySeMonster => {
        Some(Self::Creature)
      }
      AlifeClass::SeSmartTerrain | AlifeClass::ClearSkySeSmartTerrain | AlifeClass::ClearSkySeSimFaction => {
        Some(Self::SmartZone)
      }
      AlifeClass::SimSquadScripted => Some(Self::Group),
      _ => None,
    }
  }
}
