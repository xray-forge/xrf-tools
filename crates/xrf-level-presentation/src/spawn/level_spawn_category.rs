use serde::Serialize;
use xray_spawn::{AlifeClass, AlifeObject, AlifeObjectInherited, AlifeObjectItemArtefact};
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx::Section;
use xrf_renderer_contract::{RenderSpawnCategory, RenderSpawnGroup};

/// Drawing category of a spawned object, by its engine class.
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
  /// Returns an object's draw category; `None` for classes that are not drawn and for lamps not spawned on R2.
  pub fn of(inherited: &AlifeObjectInherited) -> Option<Self> {
    match inherited {
      AlifeObjectInherited::CseAlifeObjectHangingLamp(lamp) => lamp.is_spawned_on_r2().then_some(Self::Lamps),
      _ => Self::of_class(&inherited.get_class()),
    }
  }

  /// Returns the draw category of `class`, for an object made in play without a packet.
  ///
  /// `None` for classes that are not drawn, and for a hanging lamp, whose packet decides.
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
      // Characters, squads and logic volumes are not drawn as models, and a lamp's packet decides.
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

  /// Returns an object's category and visual; `None` when it is not drawn.
  pub fn get_drawn_visual(object: &AlifeObject) -> Option<(Self, &str)> {
    Some((Self::of(&object.inherited)?, object.inherited.get_visual()?))
  }

  /// Returns the render group of an object of `class` in this category: whether a new game releases it, and whether its
  /// config `section` hides it until a detector reveals it.
  pub fn get_group(
    self,
    class: &AlifeClass,
    release: Option<LevelSpawnRelease>,
    section: Option<&Section>,
  ) -> RenderSpawnGroup {
    RenderSpawnGroup {
      category: self.into(),
      is_released: release.is_some(),
      is_detector_hidden: *class == AlifeClass::CseAlifeItemArtefact
        && section.is_some_and(AlifeObjectItemArtefact::is_detector_hidden),
    }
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
