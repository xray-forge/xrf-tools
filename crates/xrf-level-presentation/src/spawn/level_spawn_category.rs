use serde::Serialize;
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx::Ltx;
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};
use xrf_spawn::{AlifeClass, AlifeObject, AlifeObjectInherited, AlifeObjectItemArtefact};

/// Spawned object category by engine class, by which the viewer groups and toggles objects.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelSpawnCategory {
  /// Physics objects, breakables, inventory boxes, vehicles, and zones drawn as a model.
  Props,
  /// Inventory items except weapons.
  Items,
  /// Firearms and grenades.
  Weapons,
  /// Hanging lamps the engine spawns on R2.
  Lamps,
}

impl LevelSpawnCategory {
  /// Returns an object's draw category; `None` for classes the viewer does not draw. A hanging lamp is drawn when its
  /// packet spawns it on R2.
  pub fn of(inherited: &AlifeObjectInherited) -> Option<Self> {
    match inherited {
      AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) => lamp.is_spawned_on_r2().then_some(Self::Lamps),
      _ => Self::of_class(&inherited.get_class()),
    }
  }

  /// Returns the draw category of an object of `class`, as an object made in play without a packet is drawn; `None` for
  /// classes the viewer does not draw and a hanging lamp, whose packet says whether it is.
  pub fn of_class(class: &AlifeClass) -> Option<Self> {
    match class {
      AlifeClass::CseAlifeObjectPhysic
      | AlifeClass::CseAlifeObjectBreakable
      | AlifeClass::CseAlifeInventoryBox
      | AlifeClass::CseAlifeCar
      | AlifeClass::CseAlifeHelicopter
      | AlifeClass::CseAlifeZoneVisual
      | AlifeClass::CseAlifeDynamicObjectVisual
      | AlifeClass::CseAlifeObjectProjector
      | AlifeClass::CseAlifePhSkeletonObject
      | AlifeClass::CseAlifeStationaryMGun => Some(Self::Props),
      AlifeClass::CseAlifeItem
      | AlifeClass::CseAlifeItemBolt
      | AlifeClass::CseAlifeItemTorch
      | AlifeClass::CseAlifeItemDocument
      | AlifeClass::CseAlifeItemExplosive
      | AlifeClass::CseAlifeItemPda
      | AlifeClass::CseAlifeItemAmmo
      | AlifeClass::CseAlifeItemArtefact
      | AlifeClass::CseAlifeItemDetector
      | AlifeClass::CseAlifeItemHelmet
      | AlifeClass::CseAlifeItemCustomOutfit => Some(Self::Items),
      AlifeClass::CseAlifeItemWeapon
      | AlifeClass::CseAlifeItemWeaponShotgun
      | AlifeClass::CseAlifeItemWeaponMagazined
      | AlifeClass::CseAlifeItemWeaponMagazinedWGl
      | AlifeClass::CseAlifeItemGrenade => Some(Self::Weapons),
      // Characters and squads, which are not in a level's spawn but for the actor and stand animated or nowhere, the
      // logic volumes, and lamps, drawn by their packets.
      AlifeClass::CseAlifeObjectHangingLamp
      | AlifeClass::SeActor
      | AlifeClass::SeStalker
      | AlifeClass::SeMonster
      | AlifeClass::CseAlifeCreatureCrow
      | AlifeClass::CseAlifeCreaturePhantom
      | AlifeClass::SimSquadScripted
      | AlifeClass::CseAlifeTrader
      | AlifeClass::CseAlifeObjectClimable
      | AlifeClass::CseAlifeGraphPoint
      | AlifeClass::CseAlifeSpaceRestrictor
      | AlifeClass::CseAlifeTeamBaseZone
      | AlifeClass::SeSmartCover
      | AlifeClass::CseAlifeAnomalousZone
      | AlifeClass::CseAlifeTorridZone
      | AlifeClass::SeSmartTerrain
      | AlifeClass::SeLevelChanger
      | AlifeClass::ClearSkySeActor
      | AlifeClass::ClearSkySeStalker
      | AlifeClass::ClearSkySeMonster
      | AlifeClass::ClearSkySeSmartTerrain
      | AlifeClass::ClearSkySeSimFaction
      | AlifeClass::Unknown => None,
    }
  }

  /// Returns an object's category and visual; `None` when drawn as nothing. Every drawn-object reader uses this rule.
  pub fn get_drawn_visual(object: &AlifeObject) -> Option<(Self, &str)> {
    Some((Self::of(&object.inherited)?, object.inherited.get_visual()?))
  }

  /// Returns the group `object` is shown in: this category, whether a new game releases it, and whether `sections`
  /// hides it until a detector reveals it.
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

  /// Returns whether `object` is an artefact its section hides until a detector reveals it.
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
