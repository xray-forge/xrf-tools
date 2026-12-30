use xrf_game_attributes::AttributeId;
use xrf_game_inventory::{Inventory, QuickSlots};
use xrf_game_loop::LoopModelRead;
use xrf_game_objects::{EntityName, ObjectId, ObjectRegistry};

use crate::model::game_model_key::GameModelKey;
use crate::model::inventory::game_inventory_model::GameInventoryModel;
use crate::model::inventory::game_item_model::GameItemModel;
use crate::model::inventory::game_quick_model::GameQuickModel;
use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

/// Subscribed read of `owner`'s inventory; empty for an object that holds nothing. The allowed weight includes boosts.
/// An owner that is an item, as a bag, has all it holds listed, with the weight loose in it and allowed there.
///
/// Keyed by the holding, ammo and item tables, the owner's hand and quick slot rows and the places of all it carries.
/// The carry weight boost is read directly, since its attribute row changes every tick satiety falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameInventoryModelRead {
  pub owner: ObjectId,
}

impl GameInventoryModelRead {
  /// Builds the model of `item`; `None` for one without a record.
  pub(crate) fn build_item(state: &GameState, item: ObjectId) -> Option<GameItemModel> {
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();

    Some(GameItemModel {
      id: item,
      entity: objects.get_entity(item)?.clone(),
      place: inventory.get_place_name(item).map(String::from),
      weight_kg: inventory.get_item_weight(objects, item),
      contents: inventory
        .is_holder(objects, item)
        .then(|| inventory.iter_held(objects, item).count()),
      uses_left: inventory
        .find_definition(objects, item)
        .and_then(|definition| definition.usage.as_ref())
        .map(|_| inventory.get_uses_left(objects, item)),
      is_kept: inventory.is_kept(objects, item),
    })
  }

  /// Returns `owner`'s quick slots that are not empty, in slot order, each with the count the owner has ready.
  fn build_quick(state: &GameState, owner: ObjectId) -> Vec<GameQuickModel> {
    let inventory: Inventory<'_> = state.get_inventory();

    (1..=QuickSlots::COUNT as u8)
      .filter_map(|slot| {
        let entity: &EntityName = inventory.get_quick_entity(owner, slot).ok()?;

        Some(GameQuickModel {
          slot,
          count: inventory.count_items(&state.world.objects, owner, entity),
          entity: entity.clone(),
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
    let max_weight: f32 = state
      .find_attribute_base(owner, AttributeId::CARRY_WEIGHT)
      .unwrap_or_default();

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
          .iter_carried(owner)
          .map(|item| stores.inventory.places.get_changed_tick(item)),
      )
      .collect(),
      state.progress.time.get_tick(),
    )
    .with_values(vec![u64::from(
      state
        .read_attributes(owner, |values| {
          values.get_current(AttributeId::CARRY_WEIGHT, max_weight)
        })
        .to_bits(),
    )])
  }

  fn build(&self, state: &GameState) -> GameInventoryModel {
    let objects: &ObjectRegistry = &state.world.objects;
    let inventory: Inventory<'_> = state.get_inventory();
    let owner: ObjectId = self.owner;

    if inventory.find_inventory(objects, owner).is_none() && inventory.is_holder(objects, owner) {
      return GameInventoryModel {
        items: inventory
          .iter_held(objects, owner)
          .filter_map(|item| Self::build_item(state, item))
          .collect(),
        weight_kg: inventory.get_loose_weight(objects, owner),
        max_weight_kg: inventory
          .find_container(objects, owner)
          .map_or(0.0, |container| container.max_weight),
        ..GameInventoryModel::default()
      };
    }

    GameInventoryModel {
      items: inventory
        .list_ready(objects, owner)
        .into_iter()
        .filter_map(|(item, _)| Self::build_item(state, item))
        .collect(),
      active_slot: inventory.get_active_slot_name(owner).map(String::from),
      quick: Self::build_quick(state, owner),
      weight_kg: inventory.get_weight(objects, owner),
      max_weight_kg: state.get_load(owner).max_carry,
    }
  }
}
