use xrf_game_attributes::{AttributeId, AttributeValues};
use xrf_game_inventory::{Inventory, ItemPlace, QuickSlots};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::model::game_model_key::GameModelKey;
use crate::model::inventory::game_inventory_model::GameInventoryModel;
use crate::model::inventory::game_item_model::GameItemModel;
use crate::model::inventory::game_quick_model::GameQuickModel;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Subscribed read of `owner`'s inventory, for the HUD's quick slots, the inventory window and `inventory`: its items,
/// hand, quick slots and weights, its carry limit as stamina weighs it, boosts included. Empty for an object that holds
/// nothing. Keyed by the holding, ammo and item tables, the owner's hand and quick slot rows with the places of what it
/// holds, and its carry weight boost, read straight as its attribute row changes every tick its satiety falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameInventoryModelRead {
  pub owner: ObjectId,
}

impl GameInventoryModelRead {
  /// `item` for a model, standing at `place`: its section, weight, an eatable's uses left and whether its
  /// owner keeps it.
  pub(crate) fn build_item(state: &GameState, item: ObjectId, place: Option<ItemPlace>) -> GameItemModel {
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();

    GameItemModel {
      id: item,
      section: objects
        .get_records()
        .get(item)
        .map(|record| record.section.clone())
        .unwrap_or_default(),
      place,
      weight_kg: inventory.get_item_weight(objects, item),
      uses_left: inventory
        .find_definition(objects, item)
        .and_then(|definition| definition.usage.as_ref())
        .map(|_| inventory.get_uses_left(objects, item)),
      is_kept: inventory.is_kept(objects, item),
    }
  }

  /// `owner`'s quick slots that name a section, in slot order, each with how many of it the owner holds.
  fn build_quick(state: &GameState, owner: ObjectId) -> Vec<GameQuickModel> {
    let inventory: Inventory<'_> = state.get_inventory();

    (1..=QuickSlots::COUNT as u8)
      .filter_map(|slot| {
        let section: &str = inventory.get_quick_section(owner, slot).ok()?;

        Some(GameQuickModel {
          slot,
          section: String::from(section),
          count: inventory.count_section(&state.world.objects, owner, section),
        })
      })
      .collect()
  }
}

impl LoopModelRead<GameState> for GameInventoryModelRead {
  type Model = GameInventoryModel;
  type Key = GameModelKey;

  fn find_key(&self, state: &GameState) -> GameModelKey {
    let objects: &ObjectRegistry = &state.world.objects;
    let stores: &GameStores = &state.world.stores;
    let owner: ObjectId = self.owner;

    GameModelKey::new(
      vec![
        objects.get_children_stamp(),
        objects.get_ammo().get_stamp(),
        objects.get_items().get_stamp(),
      ],
      [
        stores.inventory.active.get_changed_tick(owner),
        stores.inventory.quick.get_changed_tick(owner),
      ]
      .into_iter()
      .chain(
        objects
          .get_children(owner)
          .iter()
          .map(|child| stores.inventory.places.get_changed_tick(*child)),
      )
      .collect(),
      state.progress.time.get_tick(),
    )
    .with_values(vec![u64::from(
      AttributeValues::new(&state.static_data.attributes, stores.attributes.get(owner))
        .get_current(AttributeId::CARRY_WEIGHT, 0.0)
        .to_bits(),
    )])
  }

  fn build(&self, state: &GameState) -> GameInventoryModel {
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let owner: ObjectId = self.owner;

    GameInventoryModel {
      items: inventory
        .list(objects, owner)
        .into_iter()
        .map(|(item, place)| Self::build_item(state, item, Some(place)))
        .collect(),
      active_slot: inventory.get_active_slot(owner),
      quick: Self::build_quick(state, owner),
      weight_kg: inventory.get_weight(objects, owner),
      max_weight_kg: state.get_load(owner).max_carry,
    }
  }
}
