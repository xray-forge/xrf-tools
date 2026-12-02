use serde::{Deserialize, Serialize};
use xrf_spawn::{AlifeObject, AlifeObjectInherited};

use crate::objects::{LEVEL_OBJECT_KINDS, LevelObjectGroup, LevelObjectKindEntry};
use crate::spawn::LevelSpawnCategory;

/// Level object kind, by which the viewer lists, shows and draws helpers.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelObjectKind {
  Props,
  Items,
  Weapons,
  Lamps,
  /// Actor start.
  Actor,
  Stalkers,
  /// Monsters, crows and phantoms.
  Creatures,
  Traders,
  Squads,
  SmartTerrains,
  Restrictors,
  /// Anomalous and torrid zones.
  Anomalies,
  LevelChangers,
  /// Ladders.
  Climbables,
  SmartCovers,
  /// Patrol paths and their points.
  Patrols,
  /// Game graph vertices on the level.
  GraphPoints,
  /// Single-player particle systems from `level.ps_static`.
  StaticParticles,
  /// Static sounds from `level.snd_static`.
  StaticSounds,
  /// Reverb environment boxes from `level.snd_env`.
  SoundEnvironments,
  /// Volumetric fog boxes from `level.fog_vol`.
  FogVolumes,
  /// Weather modifier spheres from `level.env_mod`.
  EnvModifiers,
  /// Multiplayer respawn points from `level.game`, unused in single player.
  RespawnPoints,
  /// Static lights, the sun excluded.
  Lights,
}

impl LevelObjectKind {
  /// Returns a spawned object's kind; `None` for R1-only lamps, objects drawn as an unnamed visual, and graph points,
  /// which the game graph holds.
  pub fn of(object: &AlifeObject) -> Option<Self> {
    let inherited: &AlifeObjectInherited = &object.inherited;

    if let Some(category) = LevelSpawnCategory::of(inherited) {
      return inherited.get_visual().map(|_| category.into());
    }

    match inherited {
      AlifeObjectInherited::SeActor(_) | AlifeObjectInherited::ClearSkySeActor(_) => Some(Self::Actor),
      AlifeObjectInherited::SeStalker(_) | AlifeObjectInherited::ClearSkySeStalker(_) => Some(Self::Stalkers),
      AlifeObjectInherited::SeMonster(_)
      | AlifeObjectInherited::ClearSkySeMonster(_)
      | AlifeObjectInherited::CseAlifeCreatureCrow(_)
      | AlifeObjectInherited::CseAlifeCreaturePhantom(_) => Some(Self::Creatures),
      AlifeObjectInherited::CseAlifeTrader(_) => Some(Self::Traders),
      AlifeObjectInherited::SimSquadScripted(_) => Some(Self::Squads),
      AlifeObjectInherited::SeSmartTerrain(_) | AlifeObjectInherited::ClearSkySeSmartTerrain(_) => {
        Some(Self::SmartTerrains)
      }
      // Clear Sky's faction is a space restrictor carrying script state, as Call of Pripyat's section is a plain one.
      AlifeObjectInherited::CseAlifeSpaceRestrictor(_)
      | AlifeObjectInherited::CseAlifeTeamBaseZone(_)
      | AlifeObjectInherited::ClearSkySeSimFaction(_) => Some(Self::Restrictors),
      AlifeObjectInherited::CseAlifeAnomalousZone(_) | AlifeObjectInherited::CseAlifeTorridZone(_) => {
        Some(Self::Anomalies)
      }
      AlifeObjectInherited::SeLevelChanger(_) => Some(Self::LevelChangers),
      AlifeObjectInherited::CseAlifeObjectClimable(_) => Some(Self::Climbables),
      AlifeObjectInherited::SeSmartCover(_) => Some(Self::SmartCovers),
      // The game graph lists the vertices a graph point was compiled into, which the level holds instead.
      AlifeObjectInherited::CseAlifeGraphPoint(_) => None,
      // The drawn classes reach here only where their category leaves them out: a lamp spawned on R1 alone.
      AlifeObjectInherited::CseAlifeObjectBreakable(_)
      | AlifeObjectInherited::CseAlifeZoneVisual(_)
      | AlifeObjectInherited::CseAlifeCar(_)
      | AlifeObjectInherited::CseAlifeObjectPhysic(_)
      | AlifeObjectInherited::CseAlifeHelicopter(_)
      | AlifeObjectInherited::CseAlifeInventoryBox(_)
      | AlifeObjectInherited::CseAlifeObjectHangingLamp(_)
      | AlifeObjectInherited::CseAlifeItem(_)
      | AlifeObjectInherited::CseAlifeItemExplosive(_)
      | AlifeObjectInherited::CseAlifeItemPda(_)
      | AlifeObjectInherited::CseAlifeItemAmmo(_)
      | AlifeObjectInherited::CseAlifeItemGrenade(_)
      | AlifeObjectInherited::CseAlifeItemArtefact(_)
      | AlifeObjectInherited::CseAlifeItemWeapon(_)
      | AlifeObjectInherited::CseAlifeItemDetector(_)
      | AlifeObjectInherited::CseAlifeItemHelmet(_)
      | AlifeObjectInherited::CseAlifeItemCustomOutfit(_)
      | AlifeObjectInherited::CseAlifeItemWeaponShotgun(_)
      | AlifeObjectInherited::CseAlifeItemWeaponMagazined(_)
      | AlifeObjectInherited::CseAlifeItemWeaponMagazinedWGl(_)
      | AlifeObjectInherited::CseAlifeItemBolt(_)
      | AlifeObjectInherited::CseAlifeItemTorch(_)
      | AlifeObjectInherited::CseAlifeItemDocument(_)
      | AlifeObjectInherited::CseAlifeDynamicObjectVisual(_)
      | AlifeObjectInherited::CseAlifeObjectProjector(_)
      | AlifeObjectInherited::CseAlifePhSkeletonObject(_)
      | AlifeObjectInherited::CseAlifeStationaryMGun(_) => None,
    }
  }

  /// Returns the kind's row in the kind table.
  pub fn get_entry(self) -> &'static LevelObjectKindEntry {
    &LEVEL_OBJECT_KINDS[self as usize]
  }

  /// Returns the family the kind is listed under.
  pub fn get_group(self) -> LevelObjectGroup {
    self.get_entry().group
  }
}

impl From<LevelSpawnCategory> for LevelObjectKind {
  fn from(category: LevelSpawnCategory) -> Self {
    match category {
      LevelSpawnCategory::Props => Self::Props,
      LevelSpawnCategory::Items => Self::Items,
      LevelSpawnCategory::Weapons => Self::Weapons,
      LevelSpawnCategory::Lamps => Self::Lamps,
    }
  }
}
