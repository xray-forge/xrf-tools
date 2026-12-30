use serde::Serialize;
use xrf_game_contract::{ItemKind, ItemType};
use xrf_game_definition::{Definition, DefinitionReference, DefinitionReferenceMap};

use crate::item::item_category::ItemCategory;
use crate::item::item_gear::ItemGear;
use crate::item::item_picture::ItemPicture;
use crate::item::item_usage::ItemUsage;
use crate::slot::equip_type_kind::EquipTypeKind;
use crate::slot::slot_kind::SlotKind;

/// Inventory item: its weight, price, place, changes to its wearer, use and picture. The weapon definition says how a
/// weapon fires, and the armour definition what an outfit or helmet protects from.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ItemKind)]
pub struct ItemDefinition {
  /// Type of the item, by which systems choose their rules for it.
  pub r#type: ItemType,
  /// Category that lists show the item in.
  #[field(default = "other")]
  pub category: ItemCategory,
  /// String id of the translated name. Without it, the item is shown by the name of its definition.
  pub name: Option<String>,
  /// String id of the translated description.
  pub description: Option<String>,
  /// Whether lists of every item offer it. A template for other items or a variant of another item is not offered.
  #[field(default = true)]
  pub is_listed: bool,
  /// Model of the item, under `meshes`.
  pub visual: Option<String>,
  /// Weight of the item. An ammo box is weighed full.
  #[field(min = 0, unit = "kilograms")]
  pub weight: f32,
  /// Price before a trader's own terms.
  pub cost: u32,
  /// Slot the item fits: 1 knife, 2 pistol, 3 rifle, 4 grenade, 5 binoculars, 6 bolt, 7 outfit, 8 PDA, 9 detector, 10
  /// torch, 11 artefact, 12 helmet, 13 backpack. Without it, the item fits no slot.
  #[field(min = 1)]
  pub slot: Option<u8>,
  /// Whether the item may hang on the belt.
  #[field(default = false)]
  pub is_belt: bool,
  /// Whether a taken item goes to the ruck, rather than first to its slot or the belt.
  #[field(default = true)]
  pub is_ruck_default: bool,
  /// Equip types of the item, by which slots take it. Without any, it is kept in the pack.
  pub equip_types: Vec<DefinitionReference<EquipTypeKind>>,
  /// Places that the item adds to the slots of whoever wears it: `grants.belt = 2`. A creature without the slot gets
  /// none.
  pub grants: DefinitionReferenceMap<SlotKind, u32>,
  /// Slots of its wearer that take nothing while the item is worn.
  pub closes: Vec<DefinitionReference<SlotKind>>,
  /// Whether an owner may take the item.
  #[field(default = true)]
  pub can_take: bool,
  /// Whether the item may be sold.
  #[field(default = true)]
  pub can_trade: bool,
  /// Whether a quest needs the item, so its owner never drops it.
  #[field(default = false)]
  pub is_quest: bool,
  /// Rounds in a full box, for ammo only.
  #[field(min = 1)]
  pub box_size: Option<u16>,
  /// Changes to its wearer, and the room an outfit leaves.
  pub gear: ItemGear,
  /// Use of the item. Without it, the item cannot be used.
  pub usage: Option<ItemUsage>,
  /// Picture in the inventory. Without it, no list of items shows the item.
  pub picture: Option<ItemPicture>,
}

impl ItemDefinition {
  /// Creates an item of `type` without weight or price. Every other field has the default of a definition.
  pub fn new(r#type: ItemType) -> Self {
    Self {
      r#type,
      category: ItemCategory::Other,
      name: None,
      description: None,
      is_listed: true,
      visual: None,
      weight: 0.0,
      cost: 0,
      slot: None,
      is_belt: false,
      is_ruck_default: true,
      equip_types: Vec::new(),
      grants: DefinitionReferenceMap::new(),
      closes: Vec::new(),
      can_take: true,
      can_trade: true,
      is_quest: false,
      box_size: None,
      gear: ItemGear::default(),
      usage: None,
      picture: None,
    }
  }
}
