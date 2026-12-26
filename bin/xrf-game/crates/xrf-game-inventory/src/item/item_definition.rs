use serde::Serialize;
use xrf_game_contract::ItemKind;
use xrf_game_definition::Definition;
use xrf_spawn::ClsId;

use crate::item::item_category::ItemCategory;
use crate::item::item_class::ItemClass;
use crate::item::item_gear::ItemGear;
use crate::item::item_picture::ItemPicture;
use crate::item::item_usage::ItemUsage;

/// An inventory item: what it weighs and costs, where it is held, what it gives its wearer, how it is used up and how
/// it is shown. How a weapon fires is its weapon definition's, and what an outfit or helmet protects from its armour
/// definition's.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ItemKind)]
pub struct ItemDefinition {
  /// The class of the objects made of it, by its X-Ray name.
  pub class: ItemClass,
  /// The sort of item lists show it among.
  #[field(default = "other")]
  pub category: ItemCategory,
  /// The string its name is translated from; without it, it is shown by its definition's name.
  pub name: Option<String>,
  /// The string its description is translated from.
  pub description: Option<String>,
  /// Whether lists of every item offer it, which a template others are made from and a variant of another item are
  /// left out of.
  #[field(default = true)]
  pub is_listed: bool,
  /// The model it stands in, under `meshes`.
  pub visual: Option<String>,
  /// What it weighs, an ammo box at full.
  #[field(min = 0, unit = "kilograms")]
  pub weight: f32,
  /// Its price before a trader's own terms.
  pub cost: u32,
  /// The one slot it fits: 1 knife, 2 pistol, 3 rifle, 4 grenade, 5 binoculars, 6 bolt, 7 outfit, 8 PDA, 9 detector,
  /// 10 torch, 11 artefact, 12 helmet, 13 backpack. Without it, it fits none.
  #[field(min = 1)]
  pub slot: Option<u8>,
  /// Whether it may hang on the belt.
  #[field(default = false)]
  pub is_belt: bool,
  /// Whether one taken goes to the ruck, rather than first to its slot or the belt.
  #[field(default = true)]
  pub is_ruck_default: bool,
  /// Whether an owner may take it.
  #[field(default = true)]
  pub can_take: bool,
  /// Whether it may be sold.
  #[field(default = true)]
  pub can_trade: bool,
  /// Whether a quest needs it, so its owner never drops it.
  #[field(default = false)]
  pub is_quest: bool,
  /// Rounds in a full box, for ammo alone.
  #[field(min = 1)]
  pub box_size: Option<u16>,
  /// What it gives and leaves room for while worn or on the belt.
  pub gear: ItemGear,
  /// How its owner uses it up; without it, it is not for using.
  pub usage: Option<ItemUsage>,
  /// How the inventory shows it; without it, no list of items does.
  pub picture: Option<ItemPicture>,
}

impl ItemDefinition {
  /// An item of `class` weighing and costing nothing, everything else as a definition that leaves it out has it.
  pub fn new(class: ClsId) -> Self {
    Self {
      class: ItemClass::new(class),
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
