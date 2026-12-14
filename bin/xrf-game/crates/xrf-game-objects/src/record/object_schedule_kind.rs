use xrf_game_archive::Archived;
use xrf_spawn::AlifeClass;

/// Kind of offline-updated object, deciding when it needs updates as X-Ray's `need_update` implementations do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub enum ObjectScheduleKind {
  /// Stalker or monster (`CSE_ALifeMonsterAbstract`): updated while offline, directly controlled and alive.
  #[archived(tag = 0)]
  Creature,
  /// Smart terrain or Clear Sky faction (`CSE_ALifeSmartZone`): updated while offline and directly controlled.
  #[archived(tag = 1)]
  SmartZone,
  /// Squad (`CSE_ALifeOnlineOfflineGroup`): updated while offline, with members updated through it.
  #[archived(tag = 2)]
  Group,
}

impl ObjectScheduleKind {
  /// Returns the kind for `class`; `None` for classes never updated offline: the actor, crows, phantoms, items, zones
  /// and physical objects.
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
