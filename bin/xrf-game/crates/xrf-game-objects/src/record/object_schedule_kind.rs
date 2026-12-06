use xrf_spawn::AlifeClass;

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;

/// Kind of offline-updated object, deciding when it needs updates as X-Ray's `need_update` implementations do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectScheduleKind {
  /// Stalker or monster (`CSE_ALifeMonsterAbstract`): updated while offline, directly controlled and alive.
  Creature,
  /// Smart terrain or Clear Sky faction (`CSE_ALifeSmartZone`): updated while offline and directly controlled.
  SmartZone,
  /// Squad (`CSE_ALifeOnlineOfflineGroup`): updated while offline, with members updated through it.
  Group,
}

impl StateDigest for ObjectScheduleKind {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Creature => 0,
      Self::SmartZone => 1,
      Self::Group => 2,
    });
  }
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
