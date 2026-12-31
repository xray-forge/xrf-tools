use std::sync::Arc;

use serde::Serialize;
use xrf_game_contract::{ItemKind, ItemType};
use xrf_game_definition::{Definition, DefinitionReference, DefinitionReferenceMap};
use xrf_game_objects::ObjectId;

use crate::appearance::item_mount::ItemMount;
use crate::item::item_category::ItemCategory;
use crate::item::item_container::ItemContainer;
use crate::item::item_gear::ItemGear;
use crate::item::item_picture::ItemPicture;
use crate::slot::equip_type_kind::EquipTypeKind;
use crate::slot::slot_kind::SlotKind;
use crate::usage::item_usage::ItemUsage;

/// Inventory item: its weight, price, slots, changes to its wearer, use and picture. The weapon definition says how a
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
  /// Model of the item, under `models` or X-Ray's `meshes`.
  pub visual: Option<String>,
  /// Nodes of the model that are never shown, with all below them, as a part that a gun does not take.
  pub hidden_nodes: Vec<String>,
  /// Nodes of the model that are shown only with a round loaded, with all below them, as the rocket in a launcher's
  /// tube.
  pub loaded_nodes: Vec<String>,
  /// Nodes of the model that are shown only with a round loaded for the second attack built into a weapon, with all
  /// below them.
  pub secondary_loaded_nodes: Vec<String>,
  /// Weight of the item. An ammo box is weighed full.
  #[field(min = 0, unit = "kilograms")]
  pub weight: f32,
  /// Price before a trader's own terms.
  pub cost: u32,
  /// Equip types of the item, by which slots take it. Without any, it is kept in the pack.
  pub equip_types: Vec<DefinitionReference<EquipTypeKind>>,
  /// Places that the item adds to the slots of whoever wears it: `grants.belt = 2`. A creature without the slot gets
  /// none.
  pub grants: DefinitionReferenceMap<SlotKind, u32>,
  /// Slots of its wearer that take nothing while the item is worn.
  pub closes: Vec<DefinitionReference<SlotKind>>,
  /// Places in the slots of the item itself, for others: `slots.pouch = 2`, for a bag, or `slots.scope_mount = 1`, for
  /// a rifle.
  #[field(min = 1)]
  pub slots: DefinitionReferenceMap<SlotKind, u32>,
  /// Mounts by which the model shows what is in those slots, one for each that shows anything.
  pub mounts: Vec<ItemMount>,
  /// Room inside the item for others that are in none of its slots. Without it, the item holds what its slots take.
  pub container: Option<ItemContainer>,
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
  /// Changes to its wearer.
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
      hidden_nodes: Vec::new(),
      loaded_nodes: Vec::new(),
      secondary_loaded_nodes: Vec::new(),
      weight: 0.0,
      cost: 0,
      equip_types: Vec::new(),
      grants: DefinitionReferenceMap::new(),
      closes: Vec::new(),
      slots: DefinitionReferenceMap::new(),
      mounts: Vec::new(),
      container: None,
      can_take: true,
      can_trade: true,
      is_quest: false,
      box_size: None,
      gear: ItemGear::default(),
      usage: None,
      picture: None,
    }
  }

  /// Returns whether a model of the item may look different, by what is fitted to it or loaded in it.
  pub(crate) fn has_changing_look(&self) -> bool {
    !(self.hidden_nodes.is_empty()
      && self.loaded_nodes.is_empty()
      && self.secondary_loaded_nodes.is_empty()
      && self.mounts.is_empty())
  }

  /// Returns whether the item can hold others, in its slots or loose.
  pub fn is_holder(&self) -> bool {
    self.container.is_some() || !self.slots.is_empty()
  }

  /// Returns the nodes of the model that are not shown with nothing fitted, and with every magazine of the item loaded
  /// where `is_loaded`.
  pub fn list_unfitted_hidden_nodes(&self, is_loaded: bool) -> Vec<Arc<str>> {
    self.list_hidden_nodes(|_| None, |_, _| is_loaded)
  }

  /// Returns the nodes of the model that are not shown. `find_fitted` returns what the slot of a mount holds, and
  /// `is_loaded` whether a magazine has a round: that of a fitted item, or of the item itself for `None`, where its
  /// second one is asked for with `true`.
  pub(crate) fn list_hidden_nodes(
    &self,
    find_fitted: impl Fn(&ItemMount) -> Option<ObjectId>,
    is_loaded: impl Fn(Option<ObjectId>, bool) -> bool,
  ) -> Vec<Arc<str>> {
    let mut hidden: Vec<&String> = self.hidden_nodes.iter().collect();

    if !is_loaded(None, false) {
      hidden.extend(&self.loaded_nodes);
    }

    if !is_loaded(None, true) {
      hidden.extend(&self.secondary_loaded_nodes);
    }

    for mount in &self.mounts {
      let fitted: Option<ObjectId> = find_fitted(mount);

      hidden.extend(if fitted.is_some() {
        &mount.hidden_nodes
      } else {
        &mount.shown_nodes
      });

      if !fitted.is_some_and(|fitted| is_loaded(Some(fitted), false)) {
        hidden.extend(&mount.loaded_nodes);
      }
    }

    hidden.into_iter().map(|node| Arc::from(node.as_str())).collect()
  }
}
