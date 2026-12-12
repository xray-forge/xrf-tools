use xrf_game_objects::ObjectVisual;

use crate::item::item_usage::ItemUsage;

/// What an inventory item's section says of how it is held, as `CInventoryItem::Load` and the equipment classes' loads
/// read it: weight and cost, the slot it fits, whether it goes on the belt or to the ruck first, whether it can be
/// taken, the carrying room an outfit, backpack or artefact adds, and the share of stamina worn gear leaves; and the
/// model an item made in play stands in.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemConfig {
  /// The model an item made in play stands in (`visual`, as `CSE_ALifeItem`'s constructor sets it); `None` for a
  /// section naming none.
  pub visual: Option<ObjectVisual>,
  /// Kilograms (`inv_weight`); an ammo box's at full, scaled by the rounds left.
  pub weight: f32,
  pub cost: u32,
  /// The one slot it fits, numbered from 1 (`slot` + 1); `None` for `slot = -1`.
  pub slot: Option<u8>,
  /// Whether it may hang on the belt (`belt`).
  pub is_belt: bool,
  /// Whether a take puts it in the ruck rather than its slot or the belt (`default_to_ruck`, read only for an item
  /// with a slot or the belt, and true otherwise).
  pub is_ruck_default: bool,
  /// Whether an owner may take it (`can_take`).
  pub can_take: bool,
  pub can_trade: bool,
  /// A quest item (`quest_item`).
  pub is_quest: bool,
  /// Rounds in a full ammo box (`box_size`); `None` for anything else.
  pub box_size: Option<u16>,
  /// Artefacts an outfit lets the belt hold (`artefact_count`); zero for anything else.
  pub belt_width: u32,
  /// Whether an outfit leaves room for a helmet (`helmet_avaliable`), and for a backpack (`backpack_avaliable`).
  pub is_helmet_allowed: bool,
  pub is_backpack_allowed: bool,
  /// Kilograms an outfit, backpack or belt artefact adds to what the actor carries (`additional_inventory_weight`), and
  /// an outfit or backpack to what a stalker carries (`additional_inventory_weight2`).
  pub extra_weight: f32,
  pub extra_weight_npc: f32,
  /// The share of walking's and jumping's stamina cost an outfit, helmet or backpack leaves (`power_loss`, kept in
  /// `0.0001..=1`, `1` where the section has none); `None` for anything else.
  pub power_loss: Option<f32>,
  /// Ammo sections a weapon fires (`ammo_class`), its first the one it is made with; empty for anything else.
  pub ammo_classes: Vec<String>,
  /// How an eatable item (`S_FOOD`, which `CEatableItem` is) is used; `None` for anything else.
  pub usage: Option<ItemUsage>,
}

impl Default for ItemConfig {
  /// `CInventoryItem`'s defaults: no visual, no weight, no slot, to the ruck, takeable and tradeable.
  fn default() -> Self {
    Self {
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
      belt_width: 0,
      is_helmet_allowed: true,
      is_backpack_allowed: true,
      extra_weight: 0.0,
      extra_weight_npc: 0.0,
      power_loss: None,
      ammo_classes: Vec::new(),
      usage: None,
    }
  }
}
