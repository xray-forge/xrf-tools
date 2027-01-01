use serde::Serialize;
use xrf_game_alife::AlifePart;
use xrf_game_ballistics::{ExplosionKind, ProjectileKind};
use xrf_game_contract::{EntityKind, ItemKind};
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_health::ArmorKind;
use xrf_game_inventory::{CreatureInventoryKind, LoadoutKind};
use xrf_game_relations::FactionKind;
use xrf_game_weapons::{AmmoKind, WeaponAttachmentKind, WeaponDefinitionKind};

use crate::spawn::creature_kind::CreatureKind;

/// Entity: what an object that the world places or play makes is. It combines the parts that systems declare, and
/// several entities may share one.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = EntityKind)]
pub struct EntityDefinition {
  /// Item it is; without it, nobody carries the object.
  pub item: Option<DefinitionReference<ItemKind>>,
  /// Firearm it is.
  pub weapon: Option<DefinitionReference<WeaponDefinitionKind>>,
  /// Rounds it is a box of.
  pub ammo: Option<DefinitionReference<AmmoKind>>,
  /// Effect on a weapon it is fitted in, beside its gear; without it, nothing more.
  pub weapon_attachment: Option<DefinitionReference<WeaponAttachmentKind>>,
  /// Explosion it makes; without it, it does not explode.
  pub explosion: Option<DefinitionReference<ExplosionKind>>,
  /// Flight it makes when thrown or launched; without it, nobody throws it.
  pub projectile: Option<DefinitionReference<ProjectileKind>>,
  /// Protection it gives when worn.
  pub armor: Option<DefinitionReference<ArmorKind>>,
  /// Creature it is; without it, the object neither lives nor moves.
  pub creature: Option<DefinitionReference<CreatureKind>>,
  /// Faction of the squad or the creature it is, unless its placement or its character gives another. A creature with a
  /// faction is a person, whom others with one regard by it.
  pub faction: Option<DefinitionReference<FactionKind>>,
  /// Inventory it carries items in; without it, the object holds none and nobody searches its body.
  pub inventory: Option<DefinitionReference<CreatureInventoryKind>>,
  /// Items it starts with, beside those of its character and of its place in the world. A new game may choose other
  /// items for the player.
  pub loadout: Option<DefinitionReference<LoadoutKind>>,
  /// Whether the shell of its model stands in the way of others, as an item's always does.
  #[field(default = false)]
  pub is_solid: bool,
  /// Whether it is a box that holds items, open and taking any.
  #[field(default = false)]
  pub is_inventory_box: bool,
  /// Whether it is a smart terrain, which the custom data of its placement configures.
  #[field(default = false)]
  pub is_smart_terrain: bool,
  /// When A-Life has it online, and what updates it offline.
  pub alife: AlifePart,
  /// Config file of its custom data, under `configs`. A placement with a text of its own uses that instead.
  pub custom_data: Option<String>,
  /// Name that scripts know its object by, unless its custom data gives one. Only one object has it at a time.
  pub story_id: Option<String>,
}
