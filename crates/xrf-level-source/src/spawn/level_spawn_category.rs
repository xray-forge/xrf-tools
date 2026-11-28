use serde::Serialize;
use xrf_ltx::Ltx;
use xrf_renderer::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::{AlifeObject, AlifeObjectInherited, AlifeObjectItemArtefact};

use crate::spawn::LevelSpawnRelease;

/// What a spawned object is, by the engine class its spawn stores: what the viewer groups and toggles it by.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelSpawnCategory {
  /// Physics objects, breakables, inventory boxes, vehicles, and zones drawn as a model.
  Props,
  /// Every inventory item but a weapon.
  Items,
  /// Firearms and grenades.
  Weapons,
  /// Hanging lamps the engine spawns on R2.
  Lamps,
}

impl LevelSpawnCategory {
  /// The category an object is drawn in, or `None` for a class the viewer draws nothing of.
  pub fn of(inherited: &AlifeObjectInherited) -> Option<Self> {
    match inherited {
      AlifeObjectInherited::CseAlifeObjectPhysic(_)
      | AlifeObjectInherited::CseAlifeObjectBreakable(_)
      | AlifeObjectInherited::CseAlifeInventoryBox(_)
      | AlifeObjectInherited::CseAlifeCar(_)
      | AlifeObjectInherited::CseAlifeHelicopter(_)
      | AlifeObjectInherited::CseAlifeZoneVisual(_)
      | AlifeObjectInherited::CseAlifeDynamicObjectVisual(_)
      | AlifeObjectInherited::CseAlifeObjectProjector(_)
      | AlifeObjectInherited::CseAlifePhSkeletonObject(_)
      | AlifeObjectInherited::CseAlifeStationaryMGun(_) => Some(Self::Props),
      AlifeObjectInherited::CseAlifeItem(_)
      | AlifeObjectInherited::CseAlifeItemBolt(_)
      | AlifeObjectInherited::CseAlifeItemTorch(_)
      | AlifeObjectInherited::CseAlifeItemDocument(_)
      | AlifeObjectInherited::CseAlifeItemExplosive(_)
      | AlifeObjectInherited::CseAlifeItemPda(_)
      | AlifeObjectInherited::CseAlifeItemAmmo(_)
      | AlifeObjectInherited::CseAlifeItemArtefact(_)
      | AlifeObjectInherited::CseAlifeItemDetector(_)
      | AlifeObjectInherited::CseAlifeItemHelmet(_)
      | AlifeObjectInherited::CseAlifeItemCustomOutfit(_) => Some(Self::Items),
      AlifeObjectInherited::CseAlifeItemWeapon(_)
      | AlifeObjectInherited::CseAlifeItemWeaponShotgun(_)
      | AlifeObjectInherited::CseAlifeItemWeaponMagazined(_)
      | AlifeObjectInherited::CseAlifeItemWeaponMagazinedWGl(_)
      | AlifeObjectInherited::CseAlifeItemGrenade(_) => Some(Self::Weapons),
      AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) => lamp.is_spawned_on_r2().then_some(Self::Lamps),
      // Characters and squads, which are not in a level's spawn but for the actor and stand animated or nowhere, and
      // the logic volumes.
      AlifeObjectInherited::SeActor(_)
      | AlifeObjectInherited::SeStalker(_)
      | AlifeObjectInherited::SeMonster(_)
      | AlifeObjectInherited::CseAlifeCreatureCrow(_)
      | AlifeObjectInherited::CseAlifeCreaturePhantom(_)
      | AlifeObjectInherited::SimSquadScripted(_)
      | AlifeObjectInherited::CseAlifeTrader(_)
      | AlifeObjectInherited::CseAlifeObjectClimable(_)
      | AlifeObjectInherited::CseAlifeGraphPoint(_)
      | AlifeObjectInherited::CseAlifeSpaceRestrictor(_)
      | AlifeObjectInherited::CseAlifeTeamBaseZone(_)
      | AlifeObjectInherited::SeSmartCover(_)
      | AlifeObjectInherited::CseAlifeAnomalousZone(_)
      | AlifeObjectInherited::CseAlifeTorridZone(_)
      | AlifeObjectInherited::SeSmartTerrain(_)
      | AlifeObjectInherited::SeLevelChanger(_)
      | AlifeObjectInherited::ClearSkySeActor(_)
      | AlifeObjectInherited::ClearSkySeStalker(_)
      | AlifeObjectInherited::ClearSkySeMonster(_)
      | AlifeObjectInherited::ClearSkySeSmartTerrain(_)
      | AlifeObjectInherited::ClearSkySeSimFaction(_) => None,
    }
  }

  /// What an object is drawn in and as, or `None` for one drawn as nothing: the one rule every reader of the drawn
  /// objects goes by.
  pub fn get_drawn_visual(object: &AlifeObject) -> Option<(Self, &str)> {
    Some((Self::of(&object.inherited)?, object.inherited.get_visual()?))
  }

  /// The group `object`, drawn in this category, is shown in: the category, whether a new game releases it
  /// (`release`), and whether its section in `sections` hides it until a detector reveals it; none is so marked
  /// without them.
  pub fn get_group(
    self,
    object: &AlifeObject,
    release: Option<LevelSpawnRelease>,
    sections: Option<&Ltx>,
  ) -> RenderSpawnGroup {
    RenderSpawnGroup {
      category: self.into(),
      is_released: release.is_some(),
      is_detector_hidden: Self::is_detector_hidden(object, sections),
    }
  }

  /// Whether `object` is an artefact its section, read from `sections`, hides until a detector reveals it.
  fn is_detector_hidden(object: &AlifeObject, sections: Option<&Ltx>) -> bool {
    matches!(object.inherited, AlifeObjectInherited::CseAlifeItemArtefact(_))
      && sections
        .and_then(|sections| sections.section(&object.header.section))
        .is_some_and(AlifeObjectItemArtefact::is_detector_hidden)
  }
}

impl From<LevelSpawnCategory> for RenderSpawnCategory {
  fn from(category: LevelSpawnCategory) -> Self {
    match category {
      LevelSpawnCategory::Props => Self::Props,
      LevelSpawnCategory::Items => Self::Items,
      LevelSpawnCategory::Weapons => Self::Weapons,
      LevelSpawnCategory::Lamps => Self::Lamps,
    }
  }
}
