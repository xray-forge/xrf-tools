use xrf_enum_derive::EnumDisplay;

use crate::data::alife::script_dialect::ScriptDialect;
use crate::data::meta::cls_id::ClsId;

/// The server class a spawned object is read as: Call of Pripyat's spawnable classes (`object_factory_register.cpp`,
/// `class_registrator.script`), and Clear Sky's script classes that save other fields.
#[derive(Clone, Debug, PartialEq, Eq, EnumDisplay)]
pub enum AlifeClass {
  CseAlifeAnomalousZone,
  CseAlifeCar,
  CseAlifeCreatureCrow,
  CseAlifeCreaturePhantom,
  CseAlifeDynamicObjectVisual,
  CseAlifeGraphPoint,
  CseAlifeHelicopter,
  CseAlifeInventoryBox,
  CseAlifeItem,
  CseAlifeItemAmmo,
  CseAlifeItemArtefact,
  CseAlifeItemBolt,
  CseAlifeItemCustomOutfit,
  CseAlifeItemDetector,
  CseAlifeItemDocument,
  CseAlifeItemExplosive,
  CseAlifeItemGrenade,
  CseAlifeItemHelmet,
  CseAlifeItemPda,
  CseAlifeItemTorch,
  CseAlifeItemWeapon,
  CseAlifeItemWeaponMagazined,
  CseAlifeItemWeaponMagazinedWGl,
  CseAlifeItemWeaponShotgun,
  CseAlifeObjectBreakable,
  CseAlifeObjectClimable,
  CseAlifeObjectHangingLamp,
  CseAlifeObjectPhysic,
  CseAlifeObjectProjector,
  CseAlifePhSkeletonObject,
  CseAlifeSpaceRestrictor,
  CseAlifeStationaryMGun,
  CseAlifeTeamBaseZone,
  CseAlifeTorridZone,
  CseAlifeTrader,
  CseAlifeZoneVisual,
  SeActor,
  SeLevelChanger,
  SeMonster,
  SeSmartCover,
  SeSmartTerrain,
  SeStalker,
  SimSquadScripted,
  /// Clear Sky's `se_actor`.
  ClearSkySeActor,
  /// Clear Sky's `se_monster`.
  ClearSkySeMonster,
  /// Clear Sky's `se_sim_faction`, which Call of Pripyat has no class for.
  ClearSkySeSimFaction,
  /// Clear Sky's `se_smart_terrain`.
  ClearSkySeSmartTerrain,
  /// Clear Sky's `se_stalker`.
  ClearSkySeStalker,
  /// A class no spawn can hold, such as a rocket's `CSE_Temporary`, which is no alife object.
  Unknown,
}

impl AlifeClass {
  /// The class Call of Pripyat reads an object of `cls_id` as, every class named so a new one cannot go unmapped.
  pub fn from_cls_id(cls_id: &ClsId) -> Self {
    match cls_id {
      ClsId::AiCrow => Self::CseAlifeCreatureCrow,
      ClsId::AiGraph => Self::CseAlifeGraphPoint,
      ClsId::AiPhant => Self::CseAlifeCreaturePhantom,
      ClsId::AiStlS => Self::SeStalker,
      ClsId::AiTrdS => Self::CseAlifeTrader,
      ClsId::AmmoS => Self::CseAlifeItemAmmo,
      ClsId::Artefact => Self::CseAlifeItemArtefact,
      ClsId::CHlcpS => Self::CseAlifeHelicopter,
      ClsId::DFlare => Self::CseAlifeItem,
      ClsId::DPda => Self::CseAlifeItemPda,
      ClsId::DetAdva => Self::CseAlifeItemDetector,
      ClsId::DetElit => Self::CseAlifeItemDetector,
      ClsId::DetSimp => Self::CseAlifeItemDetector,
      ClsId::DetScie => Self::CseAlifeItemDetector,
      ClsId::EHlmet => Self::CseAlifeItemHelmet,
      ClsId::EStlk => Self::CseAlifeItemCustomOutfit,
      ClsId::GF1S => Self::CseAlifeItemGrenade,
      // Rockets are `CSE_Temporary`, which the alife simulation cannot hold.
      ClsId::GFake => Self::Unknown,
      ClsId::GRgd5S => Self::CseAlifeItemGrenade,
      ClsId::GRpg7 => Self::Unknown,
      ClsId::IIAttch => Self::CseAlifeItem,
      ClsId::IIBolt => Self::CseAlifeItemBolt,
      ClsId::IIBttch => Self::CseAlifeItem,
      ClsId::IIDoc => Self::CseAlifeItemDocument,
      ClsId::LvlChng => Self::SeLevelChanger,
      ClsId::NwAttch => Self::CseAlifeItem,
      ClsId::OBrkbl => Self::CseAlifeObjectBreakable,
      ClsId::OClmbl => Self::CseAlifeObjectClimable,
      ClsId::ODstrS => Self::CseAlifeObjectPhysic,
      ClsId::OPhysS => Self::CseAlifeObjectPhysic,
      ClsId::OSearch => Self::CseAlifeObjectProjector,
      ClsId::OnOffS => Self::SimSquadScripted,
      ClsId::PSkelet => Self::CseAlifePhSkeletonObject,
      ClsId::SActor => Self::SeActor,
      ClsId::SExplo => Self::CseAlifeItemExplosive,
      // Call of Pripyat registers no `SFACTION`; Clear Sky's faction resolves by its dialect.
      ClsId::SFaction => Self::Unknown,
      ClsId::SFood => Self::CseAlifeItem,
      ClsId::SInvBox => Self::CseAlifeInventoryBox,
      ClsId::SM209 => Self::CseAlifeItemAmmo,
      ClsId::SOG7B => Self::CseAlifeItemAmmo,
      ClsId::SPda => Self::CseAlifeItemPda,
      ClsId::SVog25 => Self::CseAlifeItemAmmo,
      ClsId::ScriptZn => Self::CseAlifeSpaceRestrictor,
      ClsId::ScrptArt => Self::CseAlifeItemArtefact,
      ClsId::ScrptCar => Self::CseAlifeCar,
      ClsId::ScrptObj => Self::CseAlifeDynamicObjectVisual,
      ClsId::SmBlood => Self::SeMonster,
      ClsId::SmBoarW => Self::SeMonster,
      ClsId::SmBurer => Self::SeMonster,
      ClsId::SmCatS => Self::SeMonster,
      ClsId::SmChims => Self::SeMonster,
      ClsId::SmContr => Self::SeMonster,
      ClsId::SmDogF => Self::SeMonster,
      ClsId::SmDogP => Self::SeMonster,
      ClsId::SmDogS => Self::SeMonster,
      ClsId::SmFlesh => Self::SeMonster,
      ClsId::SmGiant => Self::SeMonster,
      ClsId::SmIzlom => Self::SeMonster,
      ClsId::SmPDog => Self::SeMonster,
      ClsId::SmPoltr => Self::SeMonster,
      ClsId::SmRat => Self::SeMonster,
      ClsId::SmSnork => Self::SeMonster,
      ClsId::SmTushk => Self::SeMonster,
      ClsId::SmZombi => Self::SeMonster,
      ClsId::SmrtCS => Self::SeSmartCover,
      ClsId::SmrtTrrn => Self::SeSmartTerrain,
      ClsId::SoHLamp => Self::CseAlifeObjectHangingLamp,
      ClsId::SpcRsS => Self::CseAlifeSpaceRestrictor,
      ClsId::TorchS => Self::CseAlifeItemTorch,
      ClsId::WSTMGun => Self::CseAlifeStationaryMGun,
      ClsId::WpAk74 => Self::CseAlifeItemWeaponMagazinedWGl,
      ClsId::WpAshTG => Self::CseAlifeItemWeaponShotgun,
      ClsId::WpBM16 => Self::CseAlifeItemWeaponShotgun,
      ClsId::WpBinoc => Self::CseAlifeItemWeaponMagazined,
      ClsId::WpGLaun => Self::CseAlifeItem,
      ClsId::WpGroza => Self::CseAlifeItemWeaponMagazinedWGl,
      ClsId::WpHPSA => Self::CseAlifeItemWeaponMagazined,
      ClsId::WpKnife => Self::CseAlifeItemWeapon,
      ClsId::WpLR300 => Self::CseAlifeItemWeaponMagazined,
      ClsId::WpPM => Self::CseAlifeItemWeaponMagazined,
      ClsId::WpRG6 => Self::CseAlifeItemWeaponShotgun,
      ClsId::WpRPG7 => Self::CseAlifeItemWeaponMagazined,
      ClsId::WpSVD => Self::CseAlifeItemWeaponMagazined,
      ClsId::WpSVU => Self::CseAlifeItemWeaponMagazined,
      ClsId::WpScope => Self::CseAlifeItem,
      ClsId::WpSilen => Self::CseAlifeItem,
      ClsId::WpVAL => Self::CseAlifeItemWeaponMagazined,
      ClsId::ZAcidF => Self::CseAlifeAnomalousZone,
      ClsId::ZAmeba => Self::CseAlifeZoneVisual,
      ClsId::ZBFuzz => Self::CseAlifeZoneVisual,
      ClsId::ZCFire => Self::CseAlifeAnomalousZone,
      ClsId::ZDead => Self::CseAlifeAnomalousZone,
      ClsId::ZGalant => Self::CseAlifeAnomalousZone,
      ClsId::ZMbald => Self::CseAlifeAnomalousZone,
      ClsId::ZMincer => Self::CseAlifeAnomalousZone,
      ClsId::ZNoGrav => Self::CseAlifeAnomalousZone,
      ClsId::ZRadio => Self::CseAlifeAnomalousZone,
      ClsId::ZRustyH => Self::CseAlifeZoneVisual,
      ClsId::ZTeamBs => Self::CseAlifeTeamBaseZone,
      ClsId::ZTorrid => Self::CseAlifeTorridZone,
      ClsId::ZsAmeba => Self::CseAlifeZoneVisual,
      ClsId::ZsBFuzz => Self::CseAlifeZoneVisual,
      ClsId::ZsGalan => Self::CseAlifeAnomalousZone,
      ClsId::ZsMBald => Self::CseAlifeAnomalousZone,
      ClsId::ZsMince => Self::CseAlifeAnomalousZone,
      ClsId::ZsNGrav => Self::CseAlifeAnomalousZone,
      ClsId::ZsRadio => Self::CseAlifeAnomalousZone,
      ClsId::ZsTorrd => Self::CseAlifeTorridZone,
    }
  }

  /// The class an object of `cls_id` is read as under `dialect`: Clear Sky's own script class where it saves other
  /// fields than Call of Pripyat's.
  pub fn from_dialect_cls_id(cls_id: &ClsId, dialect: ScriptDialect) -> Self {
    let class: Self = Self::from_cls_id(cls_id);

    match dialect {
      ScriptDialect::CallOfPripyat => class,
      ScriptDialect::ClearSky => match (cls_id, class) {
        (ClsId::SFaction, _) => Self::ClearSkySeSimFaction,
        (_, Self::SeActor) => Self::ClearSkySeActor,
        (_, Self::SeMonster) => Self::ClearSkySeMonster,
        (_, Self::SeSmartTerrain) => Self::ClearSkySeSmartTerrain,
        (_, Self::SeStalker) => Self::ClearSkySeStalker,
        (_, class) => class,
      },
    }
  }

  /// Whether an object of this class is an inventory item, one `CSE_ALifeInventoryItem` makes, which an owner can hold.
  pub fn is_inventory_item(&self) -> bool {
    matches!(
      self,
      Self::CseAlifeItem
        | Self::CseAlifeItemAmmo
        | Self::CseAlifeItemArtefact
        | Self::CseAlifeItemBolt
        | Self::CseAlifeItemCustomOutfit
        | Self::CseAlifeItemDetector
        | Self::CseAlifeItemDocument
        | Self::CseAlifeItemExplosive
        | Self::CseAlifeItemGrenade
        | Self::CseAlifeItemHelmet
        | Self::CseAlifeItemPda
        | Self::CseAlifeItemTorch
        | Self::CseAlifeItemWeapon
        | Self::CseAlifeItemWeaponMagazined
        | Self::CseAlifeItemWeaponMagazinedWGl
        | Self::CseAlifeItemWeaponShotgun
    )
  }

  /// Whether an object of this class is a creature, one `CSE_ALifeCreatureAbstract` makes, which has health and may
  /// walk: the actor, stalkers, monsters, crows and phantoms, as `AlifeObjectInherited::get_creature` reads them.
  pub fn is_creature(&self) -> bool {
    matches!(
      self,
      Self::SeActor
        | Self::SeStalker
        | Self::SeMonster
        | Self::ClearSkySeActor
        | Self::ClearSkySeStalker
        | Self::ClearSkySeMonster
        | Self::CseAlifeCreatureCrow
        | Self::CseAlifeCreaturePhantom
    )
  }

  /// Whether an object of this class is a weapon, one `CSE_ALifeItemWeapon` makes, which keeps a magazine.
  pub fn is_weapon(&self) -> bool {
    matches!(
      self,
      Self::CseAlifeItemWeapon
        | Self::CseAlifeItemWeaponMagazined
        | Self::CseAlifeItemWeaponMagazinedWGl
        | Self::CseAlifeItemWeaponShotgun
    )
  }
}

#[cfg(test)]
mod tests {
  use crate::data::alife::script_dialect::ScriptDialect;
  use crate::data::meta::alife_class::AlifeClass;
  use crate::data::meta::cls_id::ClsId;

  // The script classes the two games disagree on resolve by dialect; the engine classes they share do not.
  #[test]
  fn resolves_the_script_classes_the_games_disagree_on() {
    for (cls_id, call_of_pripyat, clear_sky) in [
      (ClsId::SActor, AlifeClass::SeActor, AlifeClass::ClearSkySeActor),
      (ClsId::AiStlS, AlifeClass::SeStalker, AlifeClass::ClearSkySeStalker),
      (ClsId::SmDogS, AlifeClass::SeMonster, AlifeClass::ClearSkySeMonster),
      (ClsId::SmPoltr, AlifeClass::SeMonster, AlifeClass::ClearSkySeMonster),
      (
        ClsId::SmrtTrrn,
        AlifeClass::SeSmartTerrain,
        AlifeClass::ClearSkySeSmartTerrain,
      ),
      (ClsId::SFaction, AlifeClass::Unknown, AlifeClass::ClearSkySeSimFaction),
      (
        ClsId::ScriptZn,
        AlifeClass::CseAlifeSpaceRestrictor,
        AlifeClass::CseAlifeSpaceRestrictor,
      ),
      (ClsId::AiTrdS, AlifeClass::CseAlifeTrader, AlifeClass::CseAlifeTrader),
      (ClsId::SmrtCS, AlifeClass::SeSmartCover, AlifeClass::SeSmartCover),
    ] {
      assert_eq!(
        AlifeClass::from_dialect_cls_id(&cls_id, ScriptDialect::CallOfPripyat),
        call_of_pripyat,
        "{cls_id:?}"
      );
      assert_eq!(
        AlifeClass::from_dialect_cls_id(&cls_id, ScriptDialect::ClearSky),
        clear_sky,
        "{cls_id:?}"
      );
    }
  }

  // Creatures are what has health: crows and phantoms with the characters; a trader's class and a squad hold none.
  #[test]
  fn counts_the_classes_with_health_as_creatures() {
    for cls_id in [
      ClsId::SActor,
      ClsId::AiStlS,
      ClsId::SmDogS,
      ClsId::AiCrow,
      ClsId::AiPhant,
    ] {
      assert!(AlifeClass::from_cls_id(&cls_id).is_creature(), "{cls_id:?}");
    }

    for cls_id in [ClsId::AiTrdS, ClsId::OnOffS, ClsId::WpAk74, ClsId::OPhysS] {
      assert!(!AlifeClass::from_cls_id(&cls_id).is_creature(), "{cls_id:?}");
    }
  }
}
