use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxRead, LtxWrite};
use xrf_math::Vector3d;

use crate::data::alife::inherited::alife_actor::AlifeActor;
use crate::data::alife::inherited::alife_anomalous_zone::AlifeAnomalousZone;
use crate::data::alife::inherited::alife_graph_point::AlifeGraphPoint;
use crate::data::alife::inherited::alife_level_changer::AlifeLevelChanger;
use crate::data::alife::inherited::alife_monster::AlifeMonster;
use crate::data::alife::inherited::alife_object_abstract::AlifeObjectAbstract;
use crate::data::alife::inherited::alife_object_breakable::AlifeObjectBreakable;
use crate::data::alife::inherited::alife_object_car::AlifeObjectCar;
use crate::data::alife::inherited::alife_object_climable::AlifeObjectClimable;
use crate::data::alife::inherited::alife_object_creature::AlifeObjectCreature;
use crate::data::alife::inherited::alife_object_custom_zone::AlifeObjectCustomZone;
use crate::data::alife::inherited::alife_object_dynamic_visual::AlifeObjectDynamicVisual;
use crate::data::alife::inherited::alife_object_hanging_lamp::AlifeObjectHangingLamp;
use crate::data::alife::inherited::alife_object_helicopter::AlifeObjectHelicopter;
use crate::data::alife::inherited::alife_object_inventory_box::AlifeObjectInventoryBox;
use crate::data::alife::inherited::alife_object_item::AlifeObjectItem;
use crate::data::alife::inherited::alife_object_item_ammo::AlifeObjectItemAmmo;
use crate::data::alife::inherited::alife_object_item_artefact::AlifeObjectItemArtefact;
use crate::data::alife::inherited::alife_object_item_custom_outfit::AlifeObjectItemCustomOutfit;
use crate::data::alife::inherited::alife_object_item_detector::AlifeObjectItemDetector;
use crate::data::alife::inherited::alife_object_item_document::AlifeObjectItemDocument;
use crate::data::alife::inherited::alife_object_item_explosive::AlifeObjectItemExplosive;
use crate::data::alife::inherited::alife_object_item_grenade::AlifeObjectItemGrenade;
use crate::data::alife::inherited::alife_object_item_helmet::AlifeObjectItemHelmet;
use crate::data::alife::inherited::alife_object_item_pda::AlifeObjectItemPda;
use crate::data::alife::inherited::alife_object_item_torch::AlifeObjectItemTorch;
use crate::data::alife::inherited::alife_object_item_weapon::AlifeObjectItemWeapon;
use crate::data::alife::inherited::alife_object_item_weapon_magazined::AlifeObjectItemWeaponMagazined;
use crate::data::alife::inherited::alife_object_item_weapon_magazined_wgl::AlifeObjectItemWeaponMagazinedWgl;
use crate::data::alife::inherited::alife_object_item_weapon_shotgun::AlifeObjectItemWeaponShotgun;
use crate::data::alife::inherited::alife_object_motion::AlifeObjectMotion;
use crate::data::alife::inherited::alife_object_ph_skeleton_object::AlifeObjectPhSkeletonObject;
use crate::data::alife::inherited::alife_object_physic::AlifeObjectPhysic;
use crate::data::alife::inherited::alife_object_space_restrictor::AlifeObjectSpaceRestrictor;
use crate::data::alife::inherited::alife_object_stationary_mgun::AlifeObjectStationaryMgun;
use crate::data::alife::inherited::alife_object_torrid_zone::AlifeObjectTorridZone;
use crate::data::alife::inherited::alife_object_trader::AlifeObjectTrader;
use crate::data::alife::inherited::alife_object_trader_abstract::AlifeObjectTraderAbstract;
use crate::data::alife::inherited::alife_smart_cover::AlifeSmartCover;
use crate::data::alife::inherited::alife_smart_terrain::AlifeSmartTerrain;
use crate::data::alife::inherited::alife_squad::AlifeSquad;
use crate::data::alife::inherited::alife_stalker::AlifeStalker;
use crate::data::alife::inherited::alife_team_base_zone::AlifeTeamBaseZone;
use crate::data::alife::inherited::alife_zone_visual::AlifeZoneVisual;
use crate::data::alife::inherited::clear_sky::actor::alife_clear_sky_actor::AlifeClearSkyActor;
use crate::data::alife::inherited::clear_sky::alife_clear_sky_monster::AlifeClearSkyMonster;
use crate::data::alife::inherited::clear_sky::alife_clear_sky_stalker::AlifeClearSkyStalker;
use crate::data::alife::inherited::clear_sky::zone::alife_clear_sky_sim_faction::AlifeClearSkySimFaction;
use crate::data::alife::inherited::clear_sky::zone::alife_clear_sky_smart_terrain::AlifeClearSkySmartTerrain;
use crate::data::alife::packet::alife_built_fields::{AlifeBuiltDestination, AlifeBuiltFields};
use crate::data::alife::packet::alife_packets_read_write::AlifePacketsReadWrite;
use crate::data::alife::packet::spawn_layout::SpawnLayout;
use crate::data::alife::packet::spawn_packet_header::SpawnPacketHeader;
use crate::data::generic::shape::Shape;
use crate::data::meta::alife_class::AlifeClass;
use crate::data::physics::physics_net_state::PhysicsNetState;

#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AlifeObjectInherited {
  SeActor(Box<AlifeActor>),
  SeStalker(Box<AlifeStalker>),
  SeMonster(Box<AlifeMonster>),
  CseAlifeObjectBreakable(Box<AlifeObjectBreakable>),
  CseAlifeObjectClimable(Box<AlifeObjectClimable>),
  CseAlifeGraphPoint(Box<AlifeGraphPoint>),
  CseAlifeSpaceRestrictor(Box<AlifeObjectSpaceRestrictor>),
  SeSmartCover(Box<AlifeSmartCover>),
  CseAlifeAnomalousZone(Box<AlifeAnomalousZone>),
  CseAlifeTorridZone(Box<AlifeObjectTorridZone>),
  SeSmartTerrain(Box<AlifeSmartTerrain>),
  SeLevelChanger(Box<AlifeLevelChanger>),
  CseAlifeTeamBaseZone(Box<AlifeTeamBaseZone>),
  CseAlifeZoneVisual(Box<AlifeZoneVisual>),
  CseAlifeCar(Box<AlifeObjectCar>),
  CseAlifeTrader(Box<AlifeObjectTrader>),
  CseAlifeObjectPhysic(Box<AlifeObjectPhysic>),
  CseAlifeHelicopter(Box<AlifeObjectHelicopter>),
  CseAlifeInventoryBox(Box<AlifeObjectInventoryBox>),
  CseAlifeObjectHangingLamp(Box<AlifeObjectHangingLamp>),
  CseAlifeItem(Box<AlifeObjectItem>),
  CseAlifeItemExplosive(Box<AlifeObjectItemExplosive>),
  CseAlifeItemPda(Box<AlifeObjectItemPda>),
  CseAlifeItemAmmo(Box<AlifeObjectItemAmmo>),
  CseAlifeItemGrenade(Box<AlifeObjectItemGrenade>),
  CseAlifeItemArtefact(Box<AlifeObjectItemArtefact>),
  CseAlifeItemWeapon(Box<AlifeObjectItemWeapon>),
  CseAlifeItemDetector(Box<AlifeObjectItemDetector>),
  CseAlifeItemHelmet(Box<AlifeObjectItemHelmet>),
  CseAlifeItemCustomOutfit(Box<AlifeObjectItemCustomOutfit>),
  CseAlifeItemWeaponShotgun(Box<AlifeObjectItemWeaponShotgun>),
  CseAlifeItemWeaponMagazined(Box<AlifeObjectItemWeaponMagazined>),
  CseAlifeItemWeaponMagazinedWGl(Box<AlifeObjectItemWeaponMagazinedWgl>),
  CseAlifeItemBolt(Box<AlifeObjectItem>),
  CseAlifeItemTorch(Box<AlifeObjectItemTorch>),
  CseAlifeItemDocument(Box<AlifeObjectItemDocument>),
  CseAlifeCreatureCrow(Box<AlifeObjectCreature>),
  CseAlifeCreaturePhantom(Box<AlifeObjectCreature>),
  CseAlifeDynamicObjectVisual(Box<AlifeObjectDynamicVisual>),
  CseAlifeObjectProjector(Box<AlifeObjectDynamicVisual>),
  CseAlifePhSkeletonObject(Box<AlifeObjectPhSkeletonObject>),
  CseAlifeStationaryMGun(Box<AlifeObjectStationaryMgun>),
  SimSquadScripted(Box<AlifeSquad>),
  ClearSkySeActor(Box<AlifeClearSkyActor>),
  ClearSkySeStalker(Box<AlifeClearSkyStalker>),
  ClearSkySeMonster(Box<AlifeClearSkyMonster>),
  ClearSkySeSmartTerrain(Box<AlifeClearSkySmartTerrain>),
  ClearSkySeSimFaction(Box<AlifeClearSkySimFaction>),
}

impl AlifeObjectInherited {
  /// Reads the payload of `alife_class` at `layout`: each class's `STATE_Read` from the spawn packet, script fields
  /// included, and its `UPDATE_Read` from the update packet, empty for a class without update fields.
  pub(crate) fn read<S: ChunkFieldReader, U: ChunkFieldReader>(
    spawn: &mut S,
    update: &mut U,
    alife_class: &AlifeClass,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(match alife_class {
      AlifeClass::SeActor => Self::SeActor(Box::new(AlifeActor::read(spawn, update, layout)?)),
      AlifeClass::SeStalker => Self::SeStalker(Box::new(AlifeStalker::read(spawn, update, layout)?)),
      AlifeClass::SeMonster => Self::SeMonster(Box::new(AlifeMonster::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeObjectBreakable => {
        Self::CseAlifeObjectBreakable(Box::new(AlifeObjectBreakable::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeObjectClimable => {
        Self::CseAlifeObjectClimable(Box::new(AlifeObjectClimable::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeGraphPoint => {
        Self::CseAlifeGraphPoint(Box::new(AlifeGraphPoint::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeSpaceRestrictor => {
        Self::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor::read(spawn, update, layout)?))
      }
      AlifeClass::SeSmartCover => Self::SeSmartCover(Box::new(AlifeSmartCover::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeAnomalousZone => {
        Self::CseAlifeAnomalousZone(Box::new(AlifeAnomalousZone::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeTorridZone => {
        Self::CseAlifeTorridZone(Box::new(AlifeObjectTorridZone::read(spawn, update, layout)?))
      }
      AlifeClass::SeSmartTerrain => Self::SeSmartTerrain(Box::new(AlifeSmartTerrain::read(spawn, update, layout)?)),
      AlifeClass::SeLevelChanger => Self::SeLevelChanger(Box::new(AlifeLevelChanger::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeTeamBaseZone => {
        Self::CseAlifeTeamBaseZone(Box::new(AlifeTeamBaseZone::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeZoneVisual => {
        Self::CseAlifeZoneVisual(Box::new(AlifeZoneVisual::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeCar => Self::CseAlifeCar(Box::new(AlifeObjectCar::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeTrader => Self::CseAlifeTrader(Box::new(AlifeObjectTrader::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeObjectPhysic => {
        Self::CseAlifeObjectPhysic(Box::new(AlifeObjectPhysic::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeHelicopter => {
        Self::CseAlifeHelicopter(Box::new(AlifeObjectHelicopter::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeInventoryBox => {
        Self::CseAlifeInventoryBox(Box::new(AlifeObjectInventoryBox::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeObjectHangingLamp => {
        Self::CseAlifeObjectHangingLamp(Box::new(AlifeObjectHangingLamp::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItem => Self::CseAlifeItem(Box::new(AlifeObjectItem::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeItemExplosive => {
        Self::CseAlifeItemExplosive(Box::new(AlifeObjectItemExplosive::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemPda => Self::CseAlifeItemPda(Box::new(AlifeObjectItemPda::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeItemAmmo => {
        Self::CseAlifeItemAmmo(Box::new(AlifeObjectItemAmmo::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemGrenade => {
        Self::CseAlifeItemGrenade(Box::new(AlifeObjectItemGrenade::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemArtefact => {
        Self::CseAlifeItemArtefact(Box::new(AlifeObjectItemArtefact::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemWeapon => {
        Self::CseAlifeItemWeapon(Box::new(AlifeObjectItemWeapon::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemDetector => {
        Self::CseAlifeItemDetector(Box::new(AlifeObjectItemDetector::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemHelmet => {
        Self::CseAlifeItemHelmet(Box::new(AlifeObjectItemHelmet::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemCustomOutfit => {
        Self::CseAlifeItemCustomOutfit(Box::new(AlifeObjectItemCustomOutfit::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemWeaponShotgun => {
        Self::CseAlifeItemWeaponShotgun(Box::new(AlifeObjectItemWeaponShotgun::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemWeaponMagazined => {
        Self::CseAlifeItemWeaponMagazined(Box::new(AlifeObjectItemWeaponMagazined::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemWeaponMagazinedWGl => Self::CseAlifeItemWeaponMagazinedWGl(Box::new(
        AlifeObjectItemWeaponMagazinedWgl::read(spawn, update, layout)?,
      )),
      AlifeClass::CseAlifeItemBolt => Self::CseAlifeItemBolt(Box::new(AlifeObjectItem::read(spawn, update, layout)?)),
      AlifeClass::CseAlifeItemTorch => {
        Self::CseAlifeItemTorch(Box::new(AlifeObjectItemTorch::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeItemDocument => {
        Self::CseAlifeItemDocument(Box::new(AlifeObjectItemDocument::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeCreatureCrow => {
        Self::CseAlifeCreatureCrow(Box::new(AlifeObjectCreature::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeCreaturePhantom => {
        Self::CseAlifeCreaturePhantom(Box::new(AlifeObjectCreature::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeDynamicObjectVisual => {
        Self::CseAlifeDynamicObjectVisual(Box::new(AlifeObjectDynamicVisual::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeObjectProjector => {
        Self::CseAlifeObjectProjector(Box::new(AlifeObjectDynamicVisual::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifePhSkeletonObject => {
        Self::CseAlifePhSkeletonObject(Box::new(AlifeObjectPhSkeletonObject::read(spawn, update, layout)?))
      }
      AlifeClass::CseAlifeStationaryMGun => {
        Self::CseAlifeStationaryMGun(Box::new(AlifeObjectStationaryMgun::read(spawn, update, layout)?))
      }
      AlifeClass::SimSquadScripted => Self::SimSquadScripted(Box::new(AlifeSquad::read(spawn, update, layout)?)),
      AlifeClass::ClearSkySeActor => Self::ClearSkySeActor(Box::new(AlifeClearSkyActor::read(spawn, update, layout)?)),
      AlifeClass::ClearSkySeStalker => {
        Self::ClearSkySeStalker(Box::new(AlifeClearSkyStalker::read(spawn, update, layout)?))
      }
      AlifeClass::ClearSkySeMonster => {
        Self::ClearSkySeMonster(Box::new(AlifeClearSkyMonster::read(spawn, update, layout)?))
      }
      AlifeClass::ClearSkySeSmartTerrain => {
        Self::ClearSkySeSmartTerrain(Box::new(AlifeClearSkySmartTerrain::read(spawn, update, layout)?))
      }
      AlifeClass::ClearSkySeSimFaction => {
        Self::ClearSkySeSimFaction(Box::new(AlifeClearSkySimFaction::read(spawn, update, layout)?))
      }
      AlifeClass::Unknown => return Err(Self::new_unknown_class_error()),
    })
  }

  /// The error for a class no spawn can hold, which has no payload to read or import.
  fn new_unknown_class_error() -> XrfError {
    XrfError::invalid("ALife object of a class no spawn can hold")
  }

  /// The server class whose `STATE_Read` this payload is shaped for.
  pub fn get_class(&self) -> AlifeClass {
    match self {
      Self::SeActor(_) => AlifeClass::SeActor,
      Self::SeStalker(_) => AlifeClass::SeStalker,
      Self::SeMonster(_) => AlifeClass::SeMonster,
      Self::CseAlifeObjectBreakable(_) => AlifeClass::CseAlifeObjectBreakable,
      Self::CseAlifeObjectClimable(_) => AlifeClass::CseAlifeObjectClimable,
      Self::CseAlifeGraphPoint(_) => AlifeClass::CseAlifeGraphPoint,
      Self::CseAlifeSpaceRestrictor(_) => AlifeClass::CseAlifeSpaceRestrictor,
      Self::SeSmartCover(_) => AlifeClass::SeSmartCover,
      Self::CseAlifeAnomalousZone(_) => AlifeClass::CseAlifeAnomalousZone,
      Self::CseAlifeTorridZone(_) => AlifeClass::CseAlifeTorridZone,
      Self::SeSmartTerrain(_) => AlifeClass::SeSmartTerrain,
      Self::SeLevelChanger(_) => AlifeClass::SeLevelChanger,
      Self::CseAlifeTeamBaseZone(_) => AlifeClass::CseAlifeTeamBaseZone,
      Self::CseAlifeZoneVisual(_) => AlifeClass::CseAlifeZoneVisual,
      Self::CseAlifeCar(_) => AlifeClass::CseAlifeCar,
      Self::CseAlifeTrader(_) => AlifeClass::CseAlifeTrader,
      Self::CseAlifeObjectPhysic(_) => AlifeClass::CseAlifeObjectPhysic,
      Self::CseAlifeHelicopter(_) => AlifeClass::CseAlifeHelicopter,
      Self::CseAlifeInventoryBox(_) => AlifeClass::CseAlifeInventoryBox,
      Self::CseAlifeObjectHangingLamp(_) => AlifeClass::CseAlifeObjectHangingLamp,
      Self::CseAlifeItem(_) => AlifeClass::CseAlifeItem,
      Self::CseAlifeItemExplosive(_) => AlifeClass::CseAlifeItemExplosive,
      Self::CseAlifeItemPda(_) => AlifeClass::CseAlifeItemPda,
      Self::CseAlifeItemAmmo(_) => AlifeClass::CseAlifeItemAmmo,
      Self::CseAlifeItemGrenade(_) => AlifeClass::CseAlifeItemGrenade,
      Self::CseAlifeItemArtefact(_) => AlifeClass::CseAlifeItemArtefact,
      Self::CseAlifeItemWeapon(_) => AlifeClass::CseAlifeItemWeapon,
      Self::CseAlifeItemDetector(_) => AlifeClass::CseAlifeItemDetector,
      Self::CseAlifeItemHelmet(_) => AlifeClass::CseAlifeItemHelmet,
      Self::CseAlifeItemCustomOutfit(_) => AlifeClass::CseAlifeItemCustomOutfit,
      Self::CseAlifeItemWeaponShotgun(_) => AlifeClass::CseAlifeItemWeaponShotgun,
      Self::CseAlifeItemWeaponMagazined(_) => AlifeClass::CseAlifeItemWeaponMagazined,
      Self::CseAlifeItemWeaponMagazinedWGl(_) => AlifeClass::CseAlifeItemWeaponMagazinedWGl,
      Self::CseAlifeItemBolt(_) => AlifeClass::CseAlifeItemBolt,
      Self::CseAlifeItemTorch(_) => AlifeClass::CseAlifeItemTorch,
      Self::CseAlifeItemDocument(_) => AlifeClass::CseAlifeItemDocument,
      Self::CseAlifeCreatureCrow(_) => AlifeClass::CseAlifeCreatureCrow,
      Self::CseAlifeCreaturePhantom(_) => AlifeClass::CseAlifeCreaturePhantom,
      Self::CseAlifeDynamicObjectVisual(_) => AlifeClass::CseAlifeDynamicObjectVisual,
      Self::CseAlifeObjectProjector(_) => AlifeClass::CseAlifeObjectProjector,
      Self::CseAlifePhSkeletonObject(_) => AlifeClass::CseAlifePhSkeletonObject,
      Self::CseAlifeStationaryMGun(_) => AlifeClass::CseAlifeStationaryMGun,
      Self::SimSquadScripted(_) => AlifeClass::SimSquadScripted,
      Self::ClearSkySeActor(_) => AlifeClass::ClearSkySeActor,
      Self::ClearSkySeStalker(_) => AlifeClass::ClearSkySeStalker,
      Self::ClearSkySeMonster(_) => AlifeClass::ClearSkySeMonster,
      Self::ClearSkySeSmartTerrain(_) => AlifeClass::ClearSkySeSmartTerrain,
      Self::ClearSkySeSimFaction(_) => AlifeClass::ClearSkySeSimFaction,
    }
  }

  /// The abstract object every alife class inherits, which carries its game vertex, flags and custom data; `None`
  /// for a graph point, which inherits none.
  pub fn get_abstract(&self) -> Option<&AlifeObjectAbstract> {
    match self {
      Self::SeActor(object) => Some(&object.base.base.base.base),
      Self::SeStalker(object) => Some(&object.base.base.base.base.base.base),
      Self::SeMonster(object) => Some(&object.base.base.base.base.base),
      Self::CseAlifeObjectBreakable(object) => Some(&object.base.base),
      Self::CseAlifeObjectClimable(object) => Some(&object.base.base),
      Self::CseAlifeGraphPoint(_) => None,
      Self::CseAlifeSpaceRestrictor(object) => Some(&object.base),
      Self::SeSmartCover(object) => Some(&object.base.base.base),
      Self::CseAlifeAnomalousZone(object) => Some(&object.base.base.base.base),
      Self::CseAlifeTorridZone(object) => Some(&object.base.base.base),
      Self::SeSmartTerrain(object) => Some(&object.base.base.base),
      Self::SeLevelChanger(object) => Some(&object.base.base),
      Self::CseAlifeTeamBaseZone(object) => Some(&object.base.base),
      Self::CseAlifeZoneVisual(object) => Some(&object.base.base.base.base),
      Self::CseAlifeCar(object) => Some(&object.base.base),
      Self::CseAlifeTrader(object) => Some(&object.base.base),
      Self::CseAlifeObjectPhysic(object) => Some(&object.base.base),
      Self::CseAlifeHelicopter(object) => Some(&object.base.base),
      Self::CseAlifeInventoryBox(object) => Some(&object.base.base),
      Self::CseAlifeObjectHangingLamp(object) => Some(&object.base.base),
      Self::CseAlifeItem(object) => Some(&object.base.base),
      Self::CseAlifeItemExplosive(object) => Some(&object.base.base.base),
      Self::CseAlifeItemPda(object) => Some(&object.base.base.base),
      Self::CseAlifeItemAmmo(object) => Some(&object.base.base.base),
      Self::CseAlifeItemGrenade(object) => Some(&object.base.base.base),
      Self::CseAlifeItemArtefact(object) => Some(&object.base.base.base),
      Self::CseAlifeItemWeapon(object) => Some(&object.base.base.base),
      Self::CseAlifeItemDetector(object) => Some(&object.base.base.base),
      Self::CseAlifeItemHelmet(object) => Some(&object.base.base.base),
      Self::CseAlifeItemCustomOutfit(object) => Some(&object.base.base.base),
      Self::CseAlifeItemWeaponShotgun(object) => Some(&object.base.base.base.base.base),
      Self::CseAlifeItemWeaponMagazined(object) => Some(&object.base.base.base.base),
      Self::CseAlifeItemWeaponMagazinedWGl(object) => Some(&object.base.base.base.base.base),
      Self::CseAlifeItemBolt(object) => Some(&object.base.base),
      Self::CseAlifeItemTorch(object) => Some(&object.base.base.base),
      Self::CseAlifeItemDocument(object) => Some(&object.base.base.base),
      Self::CseAlifeCreatureCrow(object) => Some(&object.base.base),
      Self::CseAlifeCreaturePhantom(object) => Some(&object.base.base),
      Self::CseAlifeDynamicObjectVisual(object) => Some(&object.base),
      Self::CseAlifeObjectProjector(object) => Some(&object.base),
      Self::CseAlifePhSkeletonObject(object) => Some(&object.base.base),
      Self::CseAlifeStationaryMGun(object) => Some(&object.base.base),
      Self::SimSquadScripted(object) => Some(&object.base.base.base),
      Self::ClearSkySeActor(object) => Some(&object.base.base.base.base),
      Self::ClearSkySeStalker(object) => Some(&object.base.base.base.base.base.base),
      Self::ClearSkySeMonster(object) => Some(&object.base.base.base.base.base),
      Self::ClearSkySeSmartTerrain(object) => Some(&object.base.base.base),
      Self::ClearSkySeSimFaction(object) => Some(&object.base.base.base),
    }
  }

  /// Returns the creature part every living class inherits (`CSE_ALifeCreatureAbstract`), which holds health.
  pub fn get_creature(&self) -> Option<&AlifeObjectCreature> {
    match self {
      Self::SeActor(object) => Some(&object.base.base),
      Self::SeStalker(object) => Some(&object.base.base.base.base),
      Self::SeMonster(object) => Some(&object.base.base.base),
      Self::ClearSkySeActor(object) => Some(&object.base.base),
      Self::ClearSkySeStalker(object) => Some(&object.base.base.base.base),
      Self::ClearSkySeMonster(object) => Some(&object.base.base.base),
      Self::CseAlifeCreatureCrow(object) | Self::CseAlifeCreaturePhantom(object) => Some(object),
      _ => None,
    }
  }

  /// Returns the inventory item part every item class inherits (`CSE_ALifeInventoryItem`), which holds condition.
  pub fn get_item(&self) -> Option<&AlifeObjectItem> {
    match self {
      Self::CseAlifeItem(object) | Self::CseAlifeItemBolt(object) => Some(object),
      Self::CseAlifeItemExplosive(object) => Some(&object.base),
      Self::CseAlifeItemPda(object) => Some(&object.base),
      Self::CseAlifeItemAmmo(object) => Some(&object.base),
      Self::CseAlifeItemGrenade(object) => Some(&object.base),
      Self::CseAlifeItemArtefact(object) => Some(&object.base),
      Self::CseAlifeItemDetector(object) => Some(&object.base),
      Self::CseAlifeItemHelmet(object) => Some(&object.base),
      Self::CseAlifeItemCustomOutfit(object) => Some(&object.base),
      Self::CseAlifeItemTorch(object) => Some(&object.base),
      Self::CseAlifeItemDocument(object) => Some(&object.base),
      _ => self.get_weapon().map(|weapon| &weapon.base),
    }
  }

  /// Returns the weapon part every weapon class inherits (`CSE_ALifeItemWeapon`), which holds the magazine.
  pub fn get_weapon(&self) -> Option<&AlifeObjectItemWeapon> {
    match self {
      Self::CseAlifeItemWeapon(object) => Some(object),
      Self::CseAlifeItemWeaponMagazined(object) => Some(&object.base),
      Self::CseAlifeItemWeaponShotgun(object) => Some(&object.base.base),
      Self::CseAlifeItemWeaponMagazinedWGl(object) => Some(&object.base.base),
      _ => None,
    }
  }

  /// The abstract object [`Self::get_abstract`] reads, to change.
  pub fn get_abstract_mut(&mut self) -> Option<&mut AlifeObjectAbstract> {
    match self {
      Self::SeActor(object) => Some(&mut object.base.base.base.base),
      Self::SeStalker(object) => Some(&mut object.base.base.base.base.base.base),
      Self::SeMonster(object) => Some(&mut object.base.base.base.base.base),
      Self::CseAlifeObjectBreakable(object) => Some(&mut object.base.base),
      Self::CseAlifeObjectClimable(object) => Some(&mut object.base.base),
      Self::CseAlifeGraphPoint(_) => None,
      Self::CseAlifeSpaceRestrictor(object) => Some(&mut object.base),
      Self::SeSmartCover(object) => Some(&mut object.base.base.base),
      Self::CseAlifeAnomalousZone(object) => Some(&mut object.base.base.base.base),
      Self::CseAlifeTorridZone(object) => Some(&mut object.base.base.base),
      Self::SeSmartTerrain(object) => Some(&mut object.base.base.base),
      Self::SeLevelChanger(object) => Some(&mut object.base.base),
      Self::CseAlifeTeamBaseZone(object) => Some(&mut object.base.base),
      Self::CseAlifeZoneVisual(object) => Some(&mut object.base.base.base.base),
      Self::CseAlifeCar(object) => Some(&mut object.base.base),
      Self::CseAlifeTrader(object) => Some(&mut object.base.base),
      Self::CseAlifeObjectPhysic(object) => Some(&mut object.base.base),
      Self::CseAlifeHelicopter(object) => Some(&mut object.base.base),
      Self::CseAlifeInventoryBox(object) => Some(&mut object.base.base),
      Self::CseAlifeObjectHangingLamp(object) => Some(&mut object.base.base),
      Self::CseAlifeItem(object) => Some(&mut object.base.base),
      Self::CseAlifeItemExplosive(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemPda(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemAmmo(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemGrenade(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemArtefact(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemWeapon(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemDetector(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemHelmet(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemCustomOutfit(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemWeaponShotgun(object) => Some(&mut object.base.base.base.base.base),
      Self::CseAlifeItemWeaponMagazined(object) => Some(&mut object.base.base.base.base),
      Self::CseAlifeItemWeaponMagazinedWGl(object) => Some(&mut object.base.base.base.base.base),
      Self::CseAlifeItemBolt(object) => Some(&mut object.base.base),
      Self::CseAlifeItemTorch(object) => Some(&mut object.base.base.base),
      Self::CseAlifeItemDocument(object) => Some(&mut object.base.base.base),
      Self::CseAlifeCreatureCrow(object) => Some(&mut object.base.base),
      Self::CseAlifeCreaturePhantom(object) => Some(&mut object.base.base),
      Self::CseAlifeDynamicObjectVisual(object) => Some(&mut object.base),
      Self::CseAlifeObjectProjector(object) => Some(&mut object.base),
      Self::CseAlifePhSkeletonObject(object) => Some(&mut object.base.base),
      Self::CseAlifeStationaryMGun(object) => Some(&mut object.base.base),
      Self::SimSquadScripted(object) => Some(&mut object.base.base.base),
      Self::ClearSkySeActor(object) => Some(&mut object.base.base.base.base),
      Self::ClearSkySeStalker(object) => Some(&mut object.base.base.base.base.base.base),
      Self::ClearSkySeMonster(object) => Some(&mut object.base.base.base.base.base),
      Self::ClearSkySeSmartTerrain(object) => Some(&mut object.base.base.base),
      Self::ClearSkySeSimFaction(object) => Some(&mut object.base.base.base),
    }
  }

  /// The payload's fields xrAI fills in when it builds a game spawn, `spawn_id` aside: game and level vertices, the
  /// distance to the game vertex, a level changer's destination, an anomalous zone's artefact spawn offset.
  pub(crate) fn get_built_fields(&self, spawn_id: u16) -> AlifeBuiltFields {
    let base: Option<&AlifeObjectAbstract> = self.get_abstract();

    AlifeBuiltFields {
      spawn_id,
      game_vertex_id: base.map(|base| base.game_vertex_id),
      distance: base.map(|base| base.distance),
      level_vertex_id: base.map(|base| base.level_vertex_id),
      destination: match self {
        Self::SeLevelChanger(changer) => Some(AlifeBuiltDestination {
          game_vertex_id: changer.dest_game_vertex_id,
          level_vertex_id: changer.dest_level_vertex_id,
          position: changer.dest_position,
          direction: changer.dest_direction,
        }),
        _ => None,
      },
      artefact_position_offset: match self {
        Self::CseAlifeAnomalousZone(zone) => Some(zone.base.artefact_position_offset),
        Self::CseAlifeZoneVisual(zone) => Some(zone.base.artefact_position_offset),
        _ => None,
      },
    }
  }

  /// Sets the fields [`Self::get_built_fields`] reads, each that both `fields` and the class have.
  pub(crate) fn set_built_fields(&mut self, fields: &AlifeBuiltFields) {
    if let Some(base) = self.get_abstract_mut() {
      base.game_vertex_id = fields.game_vertex_id.unwrap_or(base.game_vertex_id);
      base.distance = fields.distance.unwrap_or(base.distance);
      base.level_vertex_id = fields.level_vertex_id.unwrap_or(base.level_vertex_id);
    }

    match (self, fields.destination, fields.artefact_position_offset) {
      (Self::SeLevelChanger(changer), Some(destination), _) => {
        changer.dest_game_vertex_id = destination.game_vertex_id;
        changer.dest_level_vertex_id = destination.level_vertex_id;
        changer.dest_position = destination.position;
        changer.dest_direction = destination.direction;
      }
      (Self::CseAlifeAnomalousZone(zone), _, Some(offset)) => zone.base.artefact_position_offset = offset,
      (Self::CseAlifeZoneVisual(zone), _, Some(offset)) => zone.base.artefact_position_offset = offset,
      _ => {}
    }
  }

  /// The volume the object encloses, for a class whose `shape()` gives it to the Level Editor: space restrictors and
  /// the classes built on them, climbable objects and smart covers. A breakable object keeps its shape in its visual.
  pub fn get_shapes(&self) -> Option<&[Shape]> {
    match self {
      Self::CseAlifeSpaceRestrictor(object) => Some(&object.shape),
      Self::SeLevelChanger(object) => Some(&object.base.shape),
      Self::CseAlifeTeamBaseZone(object) => Some(&object.base.shape),
      Self::SeSmartTerrain(object) => Some(&object.base.base.shape),
      Self::CseAlifeTorridZone(object) => Some(&object.base.base.shape),
      Self::CseAlifeAnomalousZone(object) => Some(&object.base.base.base.shape),
      Self::CseAlifeZoneVisual(object) => Some(&object.base.base.base.shape),
      Self::CseAlifeObjectClimable(object) => Some(&object.base.shape),
      Self::SeSmartCover(object) => Some(&object.base.shape),
      Self::ClearSkySeSmartTerrain(object) => Some(&object.base.base.shape),
      Self::ClearSkySeSimFaction(object) => Some(&object.base.base.shape),
      _ => None,
    }
  }

  /// The volume [`Self::get_shapes`] reads, to replace.
  pub fn get_shapes_mut(&mut self) -> Option<&mut Vec<Shape>> {
    match self {
      Self::CseAlifeSpaceRestrictor(object) => Some(&mut object.shape),
      Self::SeLevelChanger(object) => Some(&mut object.base.shape),
      Self::CseAlifeTeamBaseZone(object) => Some(&mut object.base.shape),
      Self::SeSmartTerrain(object) => Some(&mut object.base.base.shape),
      Self::CseAlifeTorridZone(object) => Some(&mut object.base.base.shape),
      Self::CseAlifeAnomalousZone(object) => Some(&mut object.base.base.base.shape),
      Self::CseAlifeZoneVisual(object) => Some(&mut object.base.base.base.shape),
      Self::CseAlifeObjectClimable(object) => Some(&mut object.base.shape),
      Self::SeSmartCover(object) => Some(&mut object.base.shape),
      Self::ClearSkySeSmartTerrain(object) => Some(&mut object.base.base.shape),
      Self::ClearSkySeSimFaction(object) => Some(&mut object.base.base.shape),
      _ => None,
    }
  }

  /// The zone a `CCustomZone` plays the object as, anomalous, visual or torrid, whose section names its idle effects;
  /// `None` for any other class.
  pub fn get_custom_zone(&self) -> Option<&AlifeObjectCustomZone> {
    match self {
      Self::CseAlifeAnomalousZone(object) => Some(&object.base.base),
      Self::CseAlifeZoneVisual(object) => Some(&object.base.base),
      Self::CseAlifeTorridZone(object) => Some(&object.base),
      _ => None,
    }
  }

  /// The object motion a torrid zone follows (`CTorridZone`); `None` for any other class.
  pub fn get_zone_motion(&self) -> Option<&AlifeObjectMotion> {
    match self {
      Self::CseAlifeTorridZone(object) => Some(&object.motion),
      _ => None,
    }
  }

  /// The visual the object is drawn as, by the name its class keeps it under (`cse_visual::visual_name`); `None` for a
  /// class drawn as nothing, and for an object naming no visual.
  pub fn get_visual(&self) -> Option<&str> {
    let name: &str = match self {
      Self::SeActor(object) => object.base.base.base.visual_name.as_str(),
      Self::SeStalker(object) => object.base.base.base.base.base.visual_name.as_str(),
      Self::SeMonster(object) => object.base.base.base.base.visual_name.as_str(),
      Self::CseAlifeObjectBreakable(object) => object.base.visual_name.as_str(),
      Self::CseAlifeCar(object) => object.base.visual_name.as_str(),
      Self::CseAlifeTrader(object) => object.base.visual_name.as_str(),
      Self::CseAlifeObjectPhysic(object) => object.base.visual_name.as_str(),
      Self::CseAlifeHelicopter(object) => object.base.visual_name.as_str(),
      Self::CseAlifeInventoryBox(object) => object.base.visual_name.as_str(),
      Self::CseAlifeObjectHangingLamp(object) => object.base.visual_name.as_str(),
      Self::CseAlifeItem(object) => object.base.visual_name.as_str(),
      Self::CseAlifeItemExplosive(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemPda(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemAmmo(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemGrenade(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemArtefact(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemWeapon(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemDetector(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemHelmet(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemCustomOutfit(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemWeaponShotgun(object) => object.base.base.base.base.visual_name.as_str(),
      Self::CseAlifeItemWeaponMagazined(object) => object.base.base.base.visual_name.as_str(),
      Self::CseAlifeItemWeaponMagazinedWGl(object) => object.base.base.base.base.visual_name.as_str(),
      Self::CseAlifeZoneVisual(object) => object.visual.visual_name.as_str(),
      Self::CseAlifeItemBolt(object) => object.base.visual_name.as_str(),
      Self::CseAlifeItemTorch(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeItemDocument(object) => object.base.base.visual_name.as_str(),
      Self::CseAlifeCreatureCrow(object) => object.base.visual_name.as_str(),
      Self::CseAlifeCreaturePhantom(object) => object.base.visual_name.as_str(),
      Self::CseAlifeDynamicObjectVisual(object) => object.visual_name.as_str(),
      Self::CseAlifeObjectProjector(object) => object.visual_name.as_str(),
      Self::CseAlifePhSkeletonObject(object) => object.base.visual_name.as_str(),
      Self::CseAlifeStationaryMGun(object) => object.base.visual_name.as_str(),
      Self::ClearSkySeActor(object) => object.base.base.base.visual_name.as_str(),
      Self::ClearSkySeStalker(object) => object.base.base.base.base.base.visual_name.as_str(),
      Self::ClearSkySeMonster(object) => object.base.base.base.base.visual_name.as_str(),
      Self::ClearSkySeSmartTerrain(_) | Self::ClearSkySeSimFaction(_) => return None,
      Self::CseAlifeObjectClimable(_)
      | Self::CseAlifeGraphPoint(_)
      | Self::CseAlifeSpaceRestrictor(_)
      | Self::SeSmartCover(_)
      | Self::CseAlifeAnomalousZone(_)
      | Self::CseAlifeTorridZone(_)
      | Self::SeSmartTerrain(_)
      | Self::SeLevelChanger(_)
      | Self::CseAlifeTeamBaseZone(_)
      | Self::SimSquadScripted(_) => return None,
    };

    (!name.is_empty()).then_some(name)
  }

  /// Get custom data of the object if it is supported by underlying alife class.
  /// Custom data is stored on the shared abstract object and reached through inheritance chains.
  pub fn get_custom_data(&self) -> Option<&String> {
    self.get_abstract().map(|it| &it.custom_data)
  }

  /// The trading part `CSE_ALifeTraderAbstract` gives the actor, stalkers and traders, which names the profile and the
  /// specific character the object is spawned as; `None` for every other class.
  pub fn get_trader(&self) -> Option<&AlifeObjectTraderAbstract> {
    match self {
      Self::SeActor(object) => Some(&object.base.trader),
      Self::SeStalker(object) => Some(&object.base.base.trader),
      Self::CseAlifeTrader(object) => Some(&object.trader),
      Self::ClearSkySeActor(object) => Some(&object.base.trader),
      Self::ClearSkySeStalker(object) => Some(&object.base.base.trader),
      Self::SeMonster(_)
      | Self::CseAlifeObjectBreakable(_)
      | Self::CseAlifeObjectClimable(_)
      | Self::CseAlifeGraphPoint(_)
      | Self::CseAlifeSpaceRestrictor(_)
      | Self::SeSmartCover(_)
      | Self::CseAlifeAnomalousZone(_)
      | Self::CseAlifeTorridZone(_)
      | Self::SeSmartTerrain(_)
      | Self::SeLevelChanger(_)
      | Self::CseAlifeTeamBaseZone(_)
      | Self::CseAlifeZoneVisual(_)
      | Self::CseAlifeCar(_)
      | Self::CseAlifeObjectPhysic(_)
      | Self::CseAlifeHelicopter(_)
      | Self::CseAlifeInventoryBox(_)
      | Self::CseAlifeObjectHangingLamp(_)
      | Self::CseAlifeItem(_)
      | Self::CseAlifeItemExplosive(_)
      | Self::CseAlifeItemPda(_)
      | Self::CseAlifeItemAmmo(_)
      | Self::CseAlifeItemGrenade(_)
      | Self::CseAlifeItemArtefact(_)
      | Self::CseAlifeItemWeapon(_)
      | Self::CseAlifeItemDetector(_)
      | Self::CseAlifeItemHelmet(_)
      | Self::CseAlifeItemCustomOutfit(_)
      | Self::CseAlifeItemWeaponShotgun(_)
      | Self::CseAlifeItemWeaponMagazined(_)
      | Self::CseAlifeItemWeaponMagazinedWGl(_)
      | Self::CseAlifeItemBolt(_)
      | Self::CseAlifeItemTorch(_)
      | Self::CseAlifeItemDocument(_)
      | Self::CseAlifeCreatureCrow(_)
      | Self::CseAlifeCreaturePhantom(_)
      | Self::CseAlifeDynamicObjectVisual(_)
      | Self::CseAlifeObjectProjector(_)
      | Self::CseAlifePhSkeletonObject(_)
      | Self::CseAlifeStationaryMGun(_)
      | Self::SimSquadScripted(_)
      | Self::ClearSkySeMonster(_)
      | Self::ClearSkySeSmartTerrain(_)
      | Self::ClearSkySeSimFaction(_) => None,
    }
  }

  /// The info portion the object gives whoever takes it: a document's (`CInfoDocument::OnH_A_Chield`); `None` for every
  /// other class, and for a document that names none. A PDA's spawn packet carries one too, but the game never reads it.
  pub fn get_info_portion(&self) -> Option<&str> {
    let info_portion: &str = match self {
      Self::CseAlifeItemDocument(object) => &object.info_portion,
      Self::CseAlifeItemPda(_)
      | Self::SeActor(_)
      | Self::SeStalker(_)
      | Self::CseAlifeTrader(_)
      | Self::ClearSkySeActor(_)
      | Self::ClearSkySeStalker(_)
      | Self::SeMonster(_)
      | Self::CseAlifeObjectBreakable(_)
      | Self::CseAlifeObjectClimable(_)
      | Self::CseAlifeGraphPoint(_)
      | Self::CseAlifeSpaceRestrictor(_)
      | Self::SeSmartCover(_)
      | Self::CseAlifeAnomalousZone(_)
      | Self::CseAlifeTorridZone(_)
      | Self::SeSmartTerrain(_)
      | Self::SeLevelChanger(_)
      | Self::CseAlifeTeamBaseZone(_)
      | Self::CseAlifeZoneVisual(_)
      | Self::CseAlifeCar(_)
      | Self::CseAlifeObjectPhysic(_)
      | Self::CseAlifeHelicopter(_)
      | Self::CseAlifeInventoryBox(_)
      | Self::CseAlifeObjectHangingLamp(_)
      | Self::CseAlifeItem(_)
      | Self::CseAlifeItemExplosive(_)
      | Self::CseAlifeItemAmmo(_)
      | Self::CseAlifeItemGrenade(_)
      | Self::CseAlifeItemArtefact(_)
      | Self::CseAlifeItemWeapon(_)
      | Self::CseAlifeItemDetector(_)
      | Self::CseAlifeItemHelmet(_)
      | Self::CseAlifeItemCustomOutfit(_)
      | Self::CseAlifeItemWeaponShotgun(_)
      | Self::CseAlifeItemWeaponMagazined(_)
      | Self::CseAlifeItemWeaponMagazinedWGl(_)
      | Self::CseAlifeItemBolt(_)
      | Self::CseAlifeItemTorch(_)
      | Self::CseAlifeCreatureCrow(_)
      | Self::CseAlifeCreaturePhantom(_)
      | Self::CseAlifeDynamicObjectVisual(_)
      | Self::CseAlifeObjectProjector(_)
      | Self::CseAlifePhSkeletonObject(_)
      | Self::CseAlifeStationaryMGun(_)
      | Self::SimSquadScripted(_)
      | Self::ClearSkySeMonster(_)
      | Self::ClearSkySeSmartTerrain(_)
      | Self::ClearSkySeSimFaction(_) => return None,
    };

    (!info_portion.is_empty()).then_some(info_portion)
  }

  /// Move the object to `position`, facing `direction`, in the update packet: a creature's position and torso, an
  /// item's or a physic object's physics state, and the body an actor saved. A class whose update packet stores no
  /// position keeps none to move.
  pub fn move_to(&mut self, position: &Vector3d, direction: &Vector3d) {
    let state: Option<&mut PhysicsNetState> = match self {
      Self::SeActor(object) => {
        object.base.move_to(position, direction);

        return;
      }
      Self::SeStalker(object) => {
        object.move_to(position, direction);

        return;
      }
      Self::SeMonster(object) => {
        object.move_to(position, direction);

        return;
      }
      Self::CseAlifeCreatureCrow(object) | Self::CseAlifeCreaturePhantom(object) => {
        object.move_to(position, direction);

        return;
      }
      Self::ClearSkySeActor(object) => {
        object.base.move_to(position, direction);

        return;
      }
      Self::ClearSkySeStalker(object) => {
        object.move_to(position, direction);

        return;
      }
      Self::ClearSkySeMonster(object) => {
        object.move_to(position, direction);

        return;
      }
      Self::CseAlifeObjectPhysic(object) => object.update_state.get_state_mut(),
      Self::CseAlifeItemBolt(object) => object.update_state.as_mut(),
      Self::CseAlifeItemTorch(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemDocument(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItem(object) => object.update_state.as_mut(),
      Self::CseAlifeItemExplosive(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemPda(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemAmmo(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemGrenade(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemArtefact(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemWeapon(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemDetector(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemHelmet(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemCustomOutfit(object) => object.base.update_state.as_mut(),
      Self::CseAlifeItemWeaponShotgun(object) => object.base.base.base.update_state.as_mut(),
      Self::CseAlifeItemWeaponMagazined(object) => object.base.base.update_state.as_mut(),
      Self::CseAlifeItemWeaponMagazinedWGl(object) => object.base.base.base.update_state.as_mut(),
      Self::CseAlifeObjectBreakable(_)
      | Self::CseAlifeObjectClimable(_)
      | Self::CseAlifeGraphPoint(_)
      | Self::CseAlifeSpaceRestrictor(_)
      | Self::SeSmartCover(_)
      | Self::CseAlifeAnomalousZone(_)
      | Self::CseAlifeTorridZone(_)
      | Self::SeSmartTerrain(_)
      | Self::SeLevelChanger(_)
      | Self::CseAlifeTeamBaseZone(_)
      | Self::CseAlifeZoneVisual(_)
      | Self::CseAlifeCar(_)
      | Self::CseAlifeTrader(_)
      | Self::CseAlifeHelicopter(_)
      | Self::CseAlifeInventoryBox(_)
      | Self::CseAlifeObjectHangingLamp(_)
      | Self::CseAlifeDynamicObjectVisual(_)
      | Self::CseAlifeObjectProjector(_)
      | Self::CseAlifePhSkeletonObject(_)
      | Self::CseAlifeStationaryMGun(_)
      | Self::SimSquadScripted(_)
      | Self::ClearSkySeSmartTerrain(_)
      | Self::ClearSkySeSimFaction(_) => None,
    };

    if let Some(state) = state {
      state.set_position(position);
    }
  }

  /// Set the update fields as the server entity holds them right after `Spawn_Read`, as each class's
  /// `AlifePacketsReadWrite::set_spawned_update` does; a class with an empty update packet has none.
  pub fn set_spawned_update(&mut self, header: &SpawnPacketHeader) {
    match self {
      Self::SeActor(object) => object.set_spawned_update(header),
      Self::SeStalker(object) => object.set_spawned_update(header),
      Self::SeMonster(object) => object.set_spawned_update(header),
      Self::CseAlifeObjectBreakable(object) => object.set_spawned_update(header),
      Self::CseAlifeObjectClimable(object) => object.set_spawned_update(header),
      Self::CseAlifeGraphPoint(object) => object.set_spawned_update(header),
      Self::CseAlifeSpaceRestrictor(object) => object.set_spawned_update(header),
      Self::SeSmartCover(object) => object.set_spawned_update(header),
      Self::CseAlifeAnomalousZone(object) => object.set_spawned_update(header),
      Self::CseAlifeTorridZone(object) => object.set_spawned_update(header),
      Self::SeSmartTerrain(object) => object.set_spawned_update(header),
      Self::SeLevelChanger(object) => object.set_spawned_update(header),
      Self::CseAlifeTeamBaseZone(object) => object.set_spawned_update(header),
      Self::CseAlifeZoneVisual(object) => object.set_spawned_update(header),
      Self::CseAlifeCar(object) => object.set_spawned_update(header),
      Self::CseAlifeTrader(object) => object.set_spawned_update(header),
      Self::CseAlifeObjectPhysic(object) => object.set_spawned_update(header),
      Self::CseAlifeHelicopter(object) => object.set_spawned_update(header),
      Self::CseAlifeInventoryBox(object) => object.set_spawned_update(header),
      Self::CseAlifeObjectHangingLamp(object) => object.set_spawned_update(header),
      Self::CseAlifeItem(object) => object.set_spawned_update(header),
      Self::CseAlifeItemExplosive(object) => object.set_spawned_update(header),
      Self::CseAlifeItemPda(object) => object.set_spawned_update(header),
      Self::CseAlifeItemAmmo(object) => object.set_spawned_update(header),
      Self::CseAlifeItemGrenade(object) => object.set_spawned_update(header),
      Self::CseAlifeItemArtefact(object) => object.set_spawned_update(header),
      Self::CseAlifeItemWeapon(object) => object.set_spawned_update(header),
      Self::CseAlifeItemDetector(object) => object.set_spawned_update(header),
      Self::CseAlifeItemHelmet(object) => object.set_spawned_update(header),
      Self::CseAlifeItemCustomOutfit(object) => object.set_spawned_update(header),
      Self::CseAlifeItemWeaponShotgun(object) => object.set_spawned_update(header),
      Self::CseAlifeItemWeaponMagazined(object) => object.set_spawned_update(header),
      Self::CseAlifeItemWeaponMagazinedWGl(object) => object.set_spawned_update(header),
      Self::CseAlifeItemBolt(object) => object.set_spawned_update(header),
      Self::CseAlifeItemTorch(object) => object.set_spawned_update(header),
      Self::CseAlifeItemDocument(object) => object.set_spawned_update(header),
      Self::CseAlifeCreatureCrow(object) => object.set_spawned_update(header),
      Self::CseAlifeCreaturePhantom(object) => object.set_spawned_update(header),
      Self::CseAlifeDynamicObjectVisual(object) => object.set_spawned_update(header),
      Self::CseAlifeObjectProjector(object) => object.set_spawned_update(header),
      Self::CseAlifePhSkeletonObject(object) => object.set_spawned_update(header),
      Self::CseAlifeStationaryMGun(object) => object.set_spawned_update(header),
      Self::SimSquadScripted(object) => object.set_spawned_update(header),
      Self::ClearSkySeActor(object) => object.set_spawned_update(header),
      Self::ClearSkySeStalker(object) => object.set_spawned_update(header),
      Self::ClearSkySeMonster(object) => object.set_spawned_update(header),
      Self::ClearSkySeSmartTerrain(object) => object.set_spawned_update(header),
      Self::ClearSkySeSimFaction(object) => object.set_spawned_update(header),
    }
  }

  /// Write the payload's spawn fields into `spawn` and its update fields into `update`, laid out as `layout`.
  pub(crate) fn write<S: ChunkFieldWriter, U: ChunkFieldWriter>(
    &self,
    spawn: &mut S,
    update: &mut U,
    layout: SpawnLayout,
  ) -> XrfResult {
    match self {
      Self::SeActor(object) => object.write(spawn, update, layout)?,
      Self::SeStalker(object) => object.write(spawn, update, layout)?,
      Self::SeMonster(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeObjectBreakable(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeObjectClimable(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeGraphPoint(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeSpaceRestrictor(object) => object.write(spawn, update, layout)?,
      Self::SeSmartCover(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeAnomalousZone(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeTorridZone(object) => object.write(spawn, update, layout)?,
      Self::SeSmartTerrain(object) => object.write(spawn, update, layout)?,
      Self::SeLevelChanger(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeTeamBaseZone(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeZoneVisual(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeCar(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeTrader(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeObjectPhysic(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeHelicopter(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeInventoryBox(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeObjectHangingLamp(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItem(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemExplosive(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemPda(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemAmmo(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemGrenade(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemArtefact(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemWeapon(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemDetector(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemHelmet(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemCustomOutfit(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemWeaponShotgun(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemWeaponMagazined(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemWeaponMagazinedWGl(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemBolt(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemTorch(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeItemDocument(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeCreatureCrow(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeCreaturePhantom(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeDynamicObjectVisual(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeObjectProjector(object) => object.write(spawn, update, layout)?,
      Self::CseAlifePhSkeletonObject(object) => object.write(spawn, update, layout)?,
      Self::CseAlifeStationaryMGun(object) => object.write(spawn, update, layout)?,
      Self::SimSquadScripted(object) => object.write(spawn, update, layout)?,
      Self::ClearSkySeActor(object) => object.write(spawn, update, layout)?,
      Self::ClearSkySeStalker(object) => object.write(spawn, update, layout)?,
      Self::ClearSkySeMonster(object) => object.write(spawn, update, layout)?,
      Self::ClearSkySeSmartTerrain(object) => object.write(spawn, update, layout)?,
      Self::ClearSkySeSimFaction(object) => object.write(spawn, update, layout)?,
    }

    Ok(())
  }

  /// Import the payload of `alife_class` from its LTX section, the keys `layout` carries.
  pub(crate) fn import<L: LtxRead>(
    section_name: &str,
    ltx: &L,
    alife_class: &AlifeClass,
    layout: SpawnLayout,
  ) -> XrfResult<Self> {
    Ok(match alife_class {
      AlifeClass::SeActor => Self::SeActor(Box::new(AlifeActor::import(section_name, ltx, layout)?)),
      AlifeClass::SeStalker => Self::SeStalker(Box::new(AlifeStalker::import(section_name, ltx, layout)?)),
      AlifeClass::SeMonster => Self::SeMonster(Box::new(AlifeMonster::import(section_name, ltx, layout)?)),
      AlifeClass::CseAlifeObjectBreakable => {
        Self::CseAlifeObjectBreakable(Box::new(AlifeObjectBreakable::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeObjectClimable => {
        Self::CseAlifeObjectClimable(Box::new(AlifeObjectClimable::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeGraphPoint => {
        Self::CseAlifeGraphPoint(Box::new(AlifeGraphPoint::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeSpaceRestrictor => {
        Self::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor::import(section_name, ltx, layout)?))
      }
      AlifeClass::SeSmartCover => Self::SeSmartCover(Box::new(AlifeSmartCover::import(section_name, ltx, layout)?)),
      AlifeClass::CseAlifeAnomalousZone => {
        Self::CseAlifeAnomalousZone(Box::new(AlifeAnomalousZone::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeTorridZone => {
        Self::CseAlifeTorridZone(Box::new(AlifeObjectTorridZone::import(section_name, ltx, layout)?))
      }
      AlifeClass::SeSmartTerrain => {
        Self::SeSmartTerrain(Box::new(AlifeSmartTerrain::import(section_name, ltx, layout)?))
      }
      AlifeClass::SeLevelChanger => {
        Self::SeLevelChanger(Box::new(AlifeLevelChanger::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeTeamBaseZone => {
        Self::CseAlifeTeamBaseZone(Box::new(AlifeTeamBaseZone::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeZoneVisual => {
        Self::CseAlifeZoneVisual(Box::new(AlifeZoneVisual::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeCar => Self::CseAlifeCar(Box::new(AlifeObjectCar::import(section_name, ltx, layout)?)),
      AlifeClass::CseAlifeTrader => {
        Self::CseAlifeTrader(Box::new(AlifeObjectTrader::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeObjectPhysic => {
        Self::CseAlifeObjectPhysic(Box::new(AlifeObjectPhysic::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeHelicopter => {
        Self::CseAlifeHelicopter(Box::new(AlifeObjectHelicopter::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeInventoryBox => {
        Self::CseAlifeInventoryBox(Box::new(AlifeObjectInventoryBox::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeObjectHangingLamp => {
        Self::CseAlifeObjectHangingLamp(Box::new(AlifeObjectHangingLamp::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItem => Self::CseAlifeItem(Box::new(AlifeObjectItem::import(section_name, ltx, layout)?)),
      AlifeClass::CseAlifeItemExplosive => {
        Self::CseAlifeItemExplosive(Box::new(AlifeObjectItemExplosive::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemPda => {
        Self::CseAlifeItemPda(Box::new(AlifeObjectItemPda::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemAmmo => {
        Self::CseAlifeItemAmmo(Box::new(AlifeObjectItemAmmo::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemGrenade => {
        Self::CseAlifeItemGrenade(Box::new(AlifeObjectItemGrenade::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemArtefact => {
        Self::CseAlifeItemArtefact(Box::new(AlifeObjectItemArtefact::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemWeapon => {
        Self::CseAlifeItemWeapon(Box::new(AlifeObjectItemWeapon::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemDetector => {
        Self::CseAlifeItemDetector(Box::new(AlifeObjectItemDetector::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemHelmet => {
        Self::CseAlifeItemHelmet(Box::new(AlifeObjectItemHelmet::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemCustomOutfit => Self::CseAlifeItemCustomOutfit(Box::new(
        AlifeObjectItemCustomOutfit::import(section_name, ltx, layout)?,
      )),
      AlifeClass::CseAlifeItemWeaponShotgun => Self::CseAlifeItemWeaponShotgun(Box::new(
        AlifeObjectItemWeaponShotgun::import(section_name, ltx, layout)?,
      )),
      AlifeClass::CseAlifeItemWeaponMagazined => Self::CseAlifeItemWeaponMagazined(Box::new(
        AlifeObjectItemWeaponMagazined::import(section_name, ltx, layout)?,
      )),
      AlifeClass::CseAlifeItemWeaponMagazinedWGl => Self::CseAlifeItemWeaponMagazinedWGl(Box::new(
        AlifeObjectItemWeaponMagazinedWgl::import(section_name, ltx, layout)?,
      )),
      AlifeClass::CseAlifeItemBolt => {
        Self::CseAlifeItemBolt(Box::new(AlifeObjectItem::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemTorch => {
        Self::CseAlifeItemTorch(Box::new(AlifeObjectItemTorch::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeItemDocument => {
        Self::CseAlifeItemDocument(Box::new(AlifeObjectItemDocument::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeCreatureCrow => {
        Self::CseAlifeCreatureCrow(Box::new(AlifeObjectCreature::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeCreaturePhantom => {
        Self::CseAlifeCreaturePhantom(Box::new(AlifeObjectCreature::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeDynamicObjectVisual => {
        Self::CseAlifeDynamicObjectVisual(Box::new(AlifeObjectDynamicVisual::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifeObjectProjector => {
        Self::CseAlifeObjectProjector(Box::new(AlifeObjectDynamicVisual::import(section_name, ltx, layout)?))
      }
      AlifeClass::CseAlifePhSkeletonObject => Self::CseAlifePhSkeletonObject(Box::new(
        AlifeObjectPhSkeletonObject::import(section_name, ltx, layout)?,
      )),
      AlifeClass::CseAlifeStationaryMGun => {
        Self::CseAlifeStationaryMGun(Box::new(AlifeObjectStationaryMgun::import(section_name, ltx, layout)?))
      }
      AlifeClass::SimSquadScripted => Self::SimSquadScripted(Box::new(AlifeSquad::import(section_name, ltx, layout)?)),
      AlifeClass::ClearSkySeActor => {
        Self::ClearSkySeActor(Box::new(AlifeClearSkyActor::import(section_name, ltx, layout)?))
      }
      AlifeClass::ClearSkySeStalker => {
        Self::ClearSkySeStalker(Box::new(AlifeClearSkyStalker::import(section_name, ltx, layout)?))
      }
      AlifeClass::ClearSkySeMonster => {
        Self::ClearSkySeMonster(Box::new(AlifeClearSkyMonster::import(section_name, ltx, layout)?))
      }
      AlifeClass::ClearSkySeSmartTerrain => {
        Self::ClearSkySeSmartTerrain(Box::new(AlifeClearSkySmartTerrain::import(section_name, ltx, layout)?))
      }
      AlifeClass::ClearSkySeSimFaction => {
        Self::ClearSkySeSimFaction(Box::new(AlifeClearSkySimFaction::import(section_name, ltx, layout)?))
      }
      AlifeClass::Unknown => return Err(Self::new_unknown_class_error()),
    })
  }

  /// Export the payload into its LTX section, the keys `layout` carries.
  pub(crate) fn export(&self, section_name: &str, ltx: &mut impl LtxWrite, layout: SpawnLayout) -> XrfResult {
    match self {
      Self::SeActor(object) => object.export(section_name, ltx, layout),
      Self::SeStalker(object) => object.export(section_name, ltx, layout),
      Self::SeMonster(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeObjectBreakable(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeObjectClimable(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeGraphPoint(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeSpaceRestrictor(object) => object.export(section_name, ltx, layout),
      Self::SeSmartCover(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeAnomalousZone(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeTorridZone(object) => object.export(section_name, ltx, layout),
      Self::SeSmartTerrain(object) => object.export(section_name, ltx, layout),
      Self::SeLevelChanger(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeTeamBaseZone(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeZoneVisual(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeCar(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeTrader(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeObjectPhysic(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeHelicopter(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeInventoryBox(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeObjectHangingLamp(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItem(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemExplosive(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemPda(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemAmmo(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemGrenade(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemArtefact(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemWeapon(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemDetector(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemHelmet(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemCustomOutfit(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemWeaponShotgun(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemWeaponMagazined(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemWeaponMagazinedWGl(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemBolt(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemTorch(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeItemDocument(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeCreatureCrow(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeCreaturePhantom(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeDynamicObjectVisual(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeObjectProjector(object) => object.export(section_name, ltx, layout),
      Self::CseAlifePhSkeletonObject(object) => object.export(section_name, ltx, layout),
      Self::CseAlifeStationaryMGun(object) => object.export(section_name, ltx, layout),
      Self::SimSquadScripted(object) => object.export(section_name, ltx, layout),
      Self::ClearSkySeActor(object) => object.export(section_name, ltx, layout),
      Self::ClearSkySeStalker(object) => object.export(section_name, ltx, layout),
      Self::ClearSkySeMonster(object) => object.export(section_name, ltx, layout),
      Self::ClearSkySeSmartTerrain(object) => object.export(section_name, ltx, layout),
      Self::ClearSkySeSimFaction(object) => object.export(section_name, ltx, layout),
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_chunk::{ChunkReader, ChunkWriter, InMemoryChunkDataSource, XrayRead};
  use xrf_error::XrfResult;
  use xrf_math::Vector3d;

  use crate::constants::NET_ACTION_UPDATE;
  use crate::data::alife::alife_object_inherited::AlifeObjectInherited;
  use crate::data::alife::inherited::alife_actor::AlifeActor;
  use crate::data::alife::inherited::alife_monster::AlifeMonster;
  use crate::data::alife::inherited::alife_stalker::AlifeStalker;
  use crate::data::alife::packet::spawn_layout::SpawnLayout;
  use crate::fixtures::GameWrittenPackets;

  // An XRF game writes Call of Pripyat's layout.
  const LAYOUT: SpawnLayout = SpawnLayout::CALL_OF_PRIPYAT;

  #[test]
  fn reads_and_writes_what_the_game_writes_for_each_class() -> XrfResult {
    for (section, class, spawn, update) in GameWrittenPackets::CLASSES {
      let spawn: Vec<u8> = GameWrittenPackets::bytes(spawn);
      let update: Vec<u8> = GameWrittenPackets::bytes(update);
      // An object's update packet opens with its action, so even an empty class's packet holds bytes to read past.
      let framed_update: Vec<u8> = [NET_ACTION_UPDATE.to_le_bytes().as_slice(), &update].concat();
      let mut spawn_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&spawn)?;
      let mut update_reader: ChunkReader<InMemoryChunkDataSource> = ChunkReader::from_bytes(&framed_update)?;

      update_reader.read_u16()?;

      let object: AlifeObjectInherited =
        AlifeObjectInherited::read(&mut spawn_reader, &mut update_reader, class, LAYOUT)?;

      spawn_reader.ensure_read(&format!("Expect the game's {section} spawn packet to be read whole"))?;
      update_reader.ensure_read(&format!("Expect the game's {section} update packet to be read whole"))?;

      let mut spawn_writer: ChunkWriter = ChunkWriter::new();
      let mut update_writer: ChunkWriter = ChunkWriter::new();

      object.write(&mut spawn_writer, &mut update_writer, LAYOUT)?;

      assert_eq!(&object.get_class(), class, "{section}");
      assert_eq!(
        (spawn_writer.buffer, update_writer.buffer),
        (spawn, update),
        "{section}"
      );
    }

    Ok(())
  }

  // Monsters carry a `character_profile` key in their sections, but no trading part reads it.
  #[test]
  fn reaches_the_trading_part_of_the_classes_that_have_one() {
    let position: Vector3d = Vector3d::new(1.0, 2.0, 3.0);
    let stalker: AlifeObjectInherited = AlifeObjectInherited::SeStalker(Box::new(AlifeStalker::new_mock(position)));
    let actor: AlifeObjectInherited = AlifeObjectInherited::SeActor(Box::new(AlifeActor::new_mock(position)));
    let monster: AlifeObjectInherited = AlifeObjectInherited::SeMonster(Box::new(AlifeMonster::new_mock(position)));

    for object in [&stalker, &actor] {
      assert!(object.get_trader().is_some(), "{:?}", object.get_class());
    }

    assert!(monster.get_trader().is_none());
  }
}
