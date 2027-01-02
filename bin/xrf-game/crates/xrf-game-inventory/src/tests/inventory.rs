use std::sync::Arc;

use xrf_game_attributes::AttributeSource;
use xrf_game_contract::ItemType;
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_objects::{
  EntityName, ObjectAmmo, ObjectId, ObjectItem, ObjectLifecycle, ObjectPlace, ObjectRegistry, ObjectWeapon,
};
use xrf_math::glam::Vec3;

use crate::inventory::inventory_error::InventoryError;
use crate::inventory::inventory_stores::InventoryStores;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_part::ItemPart;
use crate::money::money_store::MoneyStore;
use crate::place::item_place::ItemPlace;
use crate::tests::fixtures::{
  AMMO, ARTEFACT, BACKPACK, BACKPACK_SLOT, BELT_SLOT, BOLT, BREAD, CLOSED_OUTFIT, FLASK, HELMET, HELMET_SLOT, OUTFIT,
  OUTFIT_SLOT, PDA, PRIMARY_SLOT, RIFLE, RIFLE_VISUAL, SECOND_RIFLE, SIDEARM_SLOT, STATUE, TestInventory, actor,
  create, inventory, item, items, refer, slot, slot_place, stalker,
};
use crate::worn::worn_item::WornItem;

#[test]
fn take_fills_the_slot_then_the_pack_and_takes_the_first_in_hand() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (first, second) = (item(&mut registry, RIFLE), item(&mut registry, SECOND_RIFLE));

  assert_eq!(
    inventory.edit().take(&mut registry, owner, first),
    Ok(Some(slot_place(PRIMARY_SLOT)))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, second),
    Ok(Some(ItemPlace::Pack))
  );
  assert_eq!(registry.get_parent(second), Some(owner));
  assert_eq!(inventory.get().get_active_slot(owner), Some(slot(PRIMARY_SLOT)));
  assert_eq!(
    inventory.edit().take(&mut registry, owner, first),
    Err(InventoryError::AlreadyThere)
  );
}

#[test]
fn take_refuses_what_another_holds_and_what_cannot_be_taken() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let (owner, other) = (actor(&mut registry), stalker(&mut registry));
  let (rifle, statue) = (item(&mut registry, RIFLE), item(&mut registry, STATUE));

  inventory.edit().take(&mut registry, other, rifle).expect("taken");

  assert_eq!(
    inventory.edit().take(&mut registry, owner, rifle),
    Err(InventoryError::HeldElsewhere)
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, statue),
    Err(InventoryError::CannotTake)
  );
  assert_eq!(
    inventory.edit().take(&mut registry, rifle, statue),
    Err(InventoryError::NoOwner)
  );
}

#[test]
fn a_stalker_neither_slots_a_pda_nor_takes_a_rifle_in_hand() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = stalker(&mut registry);
  let (pda, rifle) = (item(&mut registry, PDA), item(&mut registry, RIFLE));

  assert_eq!(
    inventory.edit().take(&mut registry, owner, pda),
    Ok(Some(ItemPlace::Pack))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, rifle),
    Ok(Some(slot_place(PRIMARY_SLOT)))
  );
  assert_eq!(inventory.get().get_active_slot(owner), None);
}

#[test]
fn the_belt_holds_what_the_outfit_allows() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let artefacts: Vec<ObjectId> = (0..3).map(|_| item(&mut registry, ARTEFACT)).collect();
  let outfit: ObjectId = item(&mut registry, OUTFIT);

  assert_eq!(
    inventory.edit().take(&mut registry, owner, artefacts[0]),
    Ok(Some(ItemPlace::Pack))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, outfit),
    Ok(Some(slot_place(OUTFIT_SLOT)))
  );
  assert_eq!(
    inventory.get().get_active_slot(owner),
    None,
    "an outfit is never in hand"
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, artefacts[1]),
    Ok(Some(slot_place(BELT_SLOT)))
  );
  assert_eq!(
    inventory
      .edit()
      .move_to(&mut registry, owner, artefacts[0], slot_place(BELT_SLOT)),
    Ok(())
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, artefacts[2]),
    Ok(Some(ItemPlace::Pack))
  );
  assert_eq!(inventory.get().get_max_weight(&registry, owner), 35.0 + 14.0);
}

// A belt artefact's 2 kg count by its condition, and the outfit's 10 kg always in full.
#[test]
fn a_belt_artefact_adds_carry_weight_by_its_condition() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (outfit, artefact) = (item(&mut registry, OUTFIT), item(&mut registry, ARTEFACT));

  inventory.edit().take(&mut registry, owner, outfit).expect("taken");
  inventory.edit().take(&mut registry, owner, artefact).expect("taken");
  registry.set_item(artefact, ObjectItem { condition: 0.5 });
  registry.set_item(outfit, ObjectItem { condition: 0.5 });

  assert_eq!(inventory.get().get_max_weight(&registry, owner), 35.0 + 11.0);
}

#[test]
fn lists_what_a_creature_wears_by_the_part_that_counts_and_nothing_it_only_carries() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let items: [ObjectId; 4] = [OUTFIT, ARTEFACT, RIFLE, BREAD].map(|entity| item(&mut registry, entity));

  for item in items {
    inventory.edit().take(&mut registry, owner, item).expect("taken");
  }

  registry.set_item(items[0], ObjectItem { condition: 0.5 });
  registry.set_item(items[1], ObjectItem { condition: 0.25 });

  let worn: Vec<WornItem> = inventory.get().list_worn(&registry, owner);

  assert_eq!(
    worn,
    [
      WornItem {
        item: items[0],
        slot: slot(OUTFIT_SLOT),
        share: 1.0,
      },
      WornItem {
        item: items[1],
        slot: slot(BELT_SLOT),
        share: 0.25,
      },
    ]
  );

  let mut magnitudes: Vec<(ObjectId, f32)> = Vec::new();

  inventory.get().visit_modifiers(&registry, owner, &mut |sourced| {
    magnitudes.push((sourced.source, sourced.modifier.magnitude));
  });
  magnitudes.sort_by_key(|(source, _)| *source);
  assert_eq!(magnitudes, [(items[0], 10.0), (items[1], 0.5)]);
}

#[test]
fn an_outfit_with_no_room_for_a_helmet_or_backpack_moves_them_to_the_pack() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (helmet, backpack) = (item(&mut registry, HELMET), item(&mut registry, BACKPACK));
  let (closed, open) = (item(&mut registry, CLOSED_OUTFIT), item(&mut registry, OUTFIT));

  assert_eq!(
    inventory.edit().take(&mut registry, owner, helmet),
    Ok(Some(slot_place(HELMET_SLOT)))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, backpack),
    Ok(Some(slot_place(BACKPACK_SLOT)))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, closed),
    Ok(Some(slot_place(OUTFIT_SLOT)))
  );
  assert_eq!(inventory.get().get_place(helmet), Some(ItemPlace::Pack));
  assert_eq!(inventory.get().get_place(backpack), Some(ItemPlace::Pack));

  // An outfit put on from the pack moves them to the pack in the same way.
  assert_eq!(
    inventory.edit().take(&mut registry, owner, open),
    Ok(Some(ItemPlace::Pack))
  );
  inventory
    .edit()
    .move_to(&mut registry, owner, closed, ItemPlace::Pack)
    .expect("moved");
  inventory
    .edit()
    .move_to(&mut registry, owner, helmet, slot_place(HELMET_SLOT))
    .expect("moved");
  inventory
    .edit()
    .move_to(&mut registry, owner, closed, slot_place(OUTFIT_SLOT))
    .expect("moved");

  assert_eq!(inventory.get().get_place(helmet), Some(ItemPlace::Pack));
}

#[test]
fn an_owner_returns_from_offline_with_its_items_and_its_hand_as_they_were() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = stalker(&mut registry);
  let items: Vec<ObjectId> = [RIFLE, SECOND_RIFLE, HELMET]
    .into_iter()
    .map(|entity| {
      let taken: ObjectId = item(&mut registry, entity);

      inventory.edit().take(&mut registry, owner, taken).expect("taken");

      taken
    })
    .collect();

  // By its rules alone the owner would wear the helmet and have the first rifle in the slot.
  for (item, place) in [
    (items[2], ItemPlace::Pack),
    (items[0], ItemPlace::Pack),
    (items[1], slot_place(PRIMARY_SLOT)),
  ] {
    inventory
      .edit()
      .move_to(&mut registry, owner, item, place)
      .expect("moved");
  }

  inventory.edit().give_money(&registry, owner, 50).expect("given");

  let rows: InventoryStores = inventory.stores.clone();

  registry.take_offline(owner);
  inventory.stores.forget(&registry.take_lifecycle());
  assert_eq!(inventory.stores, rows);

  registry.bring_online(owner, 8);

  let lifecycle: ObjectLifecycle = registry.take_lifecycle();

  inventory.stores.forget(&lifecycle);
  assert_eq!(inventory.edit().place_online(&registry, &lifecycle), 0);
  assert_eq!(inventory.stores, rows);
  assert_eq!(inventory.get().get_active_item(&registry, owner), Some(items[1]));

  registry.release(owner);
  inventory.stores.forget(&registry.take_lifecycle());
  assert!(items.iter().all(|item| inventory.get().get_place(*item).is_none()));
  assert_eq!(inventory.get().get_active_slot(owner), None);
  assert_eq!(inventory.stores.money, MoneyStore::default());
}

#[test]
fn a_hand_whose_item_was_released_empties_and_takes_the_next_one() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);

  for entity in [RIFLE, BOLT] {
    let taken: ObjectId = item(&mut registry, entity);

    inventory.edit().take(&mut registry, owner, taken).expect("taken");
    assert_eq!(inventory.get().get_active_item(&registry, owner), Some(taken));
    registry.release(taken);

    let lifecycle: ObjectLifecycle = registry.take_lifecycle();

    inventory.stores.forget(&lifecycle);
    inventory.edit().settle_released(&registry, &lifecycle);
    assert_eq!(inventory.get().get_active_slot(owner), None);
  }
}

#[test]
fn an_owner_puts_on_what_it_was_given_offline_beside_what_it_kept() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let helmet: ObjectId = item(&mut registry, HELMET);

  inventory.edit().take(&mut registry, owner, helmet).expect("taken");
  registry.take_offline(owner);

  let outfit: ObjectId = inventory
    .edit()
    .give(&mut registry, owner, &EntityName::new(CLOSED_OUTFIT))
    .expect("given");

  assert_eq!(inventory.get().get_place(helmet), Some(slot_place(HELMET_SLOT)));
  assert_eq!(inventory.get().get_place(outfit), None);

  registry.bring_online(owner, 8);
  inventory.edit().place_held(&registry, owner);

  assert_eq!(inventory.get().get_place(outfit), Some(slot_place(OUTFIT_SLOT)));
  assert_eq!(
    inventory.get().get_place(helmet),
    Some(ItemPlace::Pack),
    "the outfit closes its slot"
  );
}

#[test]
fn give_leaves_an_offline_owners_item_unplaced_until_it_comes_online() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);

  registry.take_offline(owner);

  let rifle: ObjectId = inventory
    .edit()
    .give(&mut registry, owner, &EntityName::new(RIFLE))
    .expect("given");

  assert_eq!(registry.get_parent(rifle), Some(owner));
  assert!(!registry.is_online(rifle));
  assert_eq!(inventory.get().get_place(rifle), None);

  registry.bring_online(owner, 8);

  assert_eq!(inventory.edit().place_held(&registry, owner), 1);
  assert_eq!(inventory.get().get_place(rifle), Some(slot_place(PRIMARY_SLOT)));
}

#[test]
fn take_hands_an_item_offline_with_an_offline_owner_and_places_it_nowhere() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);

  registry.bring_online(rifle, 0);
  registry.take_offline(owner);

  assert_eq!(inventory.edit().take(&mut registry, owner, rifle), Ok(None));
  assert_eq!(registry.get_parent(rifle), Some(owner));
  assert!(!registry.is_online(rifle));
  assert_eq!(inventory.get().get_place(rifle), None);
}

#[test]
fn moving_out_of_the_slot_in_hand_empties_the_hand() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);

  inventory.edit().take(&mut registry, owner, rifle).expect("taken");

  assert_eq!(
    inventory.edit().move_to(&mut registry, owner, rifle, ItemPlace::Pack),
    Ok(())
  );
  assert_eq!(inventory.get().get_active_slot(owner), None);
  assert_eq!(
    inventory
      .edit()
      .move_to(&mut registry, owner, rifle, slot_place(SIDEARM_SLOT)),
    Err(InventoryError::SlotRefused)
  );
  assert_eq!(
    inventory
      .edit()
      .move_to(&mut registry, owner, rifle, slot_place(PRIMARY_SLOT)),
    Ok(())
  );
  assert_eq!(inventory.get().get_active_slot(owner), Some(slot(PRIMARY_SLOT)));
}

#[test]
fn activate_toggles_a_slot_in_hand() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);

  inventory.edit().take(&mut registry, owner, rifle).expect("taken");

  assert_eq!(
    inventory.edit().activate(&registry, owner, &[slot(PRIMARY_SLOT)]),
    Ok(None)
  );
  assert_eq!(
    inventory.edit().activate(&registry, owner, &[slot(PRIMARY_SLOT)]),
    Ok(Some(slot(PRIMARY_SLOT)))
  );
  assert_eq!(
    inventory.edit().activate(&registry, owner, &[slot(SIDEARM_SLOT)]),
    Err(InventoryError::CannotActivate)
  );
}

#[test]
fn weight_scales_ammo_by_the_rounds_left() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (rifle, ammo) = (item(&mut registry, RIFLE), item(&mut registry, AMMO));

  registry.set_ammo(ammo, ObjectAmmo { rounds: 15 });
  inventory.edit().take(&mut registry, owner, rifle).expect("taken");
  inventory.edit().take(&mut registry, owner, ammo).expect("taken");

  assert!((inventory.get().get_weight(&registry, owner) - 3.15).abs() < 1e-5);
}

#[test]
fn a_stalker_refuses_what_it_cannot_carry() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = stalker(&mut registry);
  let rifles: Vec<ObjectId> = (0..12).map(|_| item(&mut registry, RIFLE)).collect();

  for rifle in &rifles[..11] {
    inventory.edit().take(&mut registry, owner, *rifle).expect("taken");
  }

  assert_eq!(
    inventory.edit().take(&mut registry, owner, rifles[11]),
    Err(InventoryError::TooHeavy)
  );
}

#[test]
fn drop_lets_the_item_go_where_asked() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);
  let place: ObjectPlace = ObjectPlace {
    position: Vec3::new(1.0, 2.0, 3.0),
    direction: Vec3::ZERO,
    level: Some(LevelId::new(0, "shore")),
    game_vertex: Some(GraphVertexId::of_index(0)),
  };

  inventory.edit().take(&mut registry, owner, rifle).expect("taken");

  assert_eq!(inventory.edit().drop_item(&mut registry, owner, rifle, place), Ok(()));
  assert_eq!(registry.get_parent(rifle), None);
  assert_eq!(inventory.get().get_place(rifle), None);
  assert_eq!(inventory.get().get_active_slot(owner), None);
  assert_eq!(
    registry.get_records().get(rifle).map(|it| it.position),
    Some(place.position)
  );
  assert_eq!(
    inventory.edit().drop_item(&mut registry, owner, rifle, place),
    Err(InventoryError::NotHeld)
  );
}

#[test]
fn give_makes_a_held_online_item_in_its_sections_visual_and_a_full_ammo_box() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = inventory
    .edit()
    .give(&mut registry, owner, &EntityName::new(RIFLE))
    .expect("given");
  let ammo: ObjectId = inventory
    .edit()
    .give(&mut registry, owner, &EntityName::new(AMMO))
    .expect("given");

  assert_eq!(registry.get_parent(rifle), Some(owner));
  assert!(registry.is_online(rifle));
  assert_eq!(inventory.get().get_place(rifle), Some(slot_place(PRIMARY_SLOT)));
  assert_eq!(registry.get_ammo().get(ammo).map(|it| it.rounds), Some(30));
  // The visual comes from the entity, as in `CSE_ALifeItem`. The entity of the ammo box names none.
  assert_eq!(
    registry.get_visuals().get(rifle).map(|it| &*it.name),
    Some(RIFLE_VISUAL)
  );
  assert!(registry.get_visuals().get(ammo).is_none());
  // Only the weapon gets a magazine, which starts empty, as in `CSE_ALifeItemWeapon`.
  assert_eq!(
    registry.get_items().get(rifle).map(|it| it.condition),
    Some(ObjectItem::NEW_CONDITION)
  );
  assert_eq!(registry.get_weapons().get(rifle).map(|it| it.rounds), Some(0));
  assert!(registry.get_weapons().get(ammo).is_none());
  assert_eq!(
    inventory
      .edit()
      .give(&mut registry, owner, &EntityName::new("esc_lamp")),
    Err(InventoryError::NoItem)
  );
}

#[test]
fn a_made_item_is_filled_as_a_new_one_and_anything_else_left_alone() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let items: Arc<ItemDefinitions> = items();
  let rifle: ObjectId = item(&mut registry, RIFLE);
  let ammo: ObjectId = item(&mut registry, AMMO);
  let lamp: ObjectId = create(&mut registry, "esc_lamp");

  assert!(items.fill_made(&mut registry, rifle));
  assert!(items.fill_made(&mut registry, ammo));
  assert!(!items.fill_made(&mut registry, lamp), "it is no item");

  assert_eq!(
    registry.get_items().get(rifle).map(|it| it.condition),
    Some(ObjectItem::NEW_CONDITION)
  );
  assert_eq!(
    registry.get_visuals().get(rifle).map(|it| &*it.name),
    Some(RIFLE_VISUAL)
  );
  assert_eq!(registry.get_weapons().get(rifle).map(|it| it.rounds), Some(0));
  assert_eq!(registry.get_ammo().get(ammo).map(|it| it.rounds), Some(30));
  assert!(registry.get_weapons().get(ammo).is_none());
  assert!(registry.get_items().get(lamp).is_none());
}

#[test]
fn a_knife_has_a_weapons_state_and_binoculars_none() {
  for (r#type, has_state) in [(ItemType::Knife, true), (ItemType::Binoculars, false)] {
    let mut registry: ObjectRegistry = ObjectRegistry::default();
    let mut inventory: TestInventory = inventory();
    let made: ObjectId = item(&mut registry, BREAD);

    inventory.edit_item(BREAD, |bread| bread.r#type = r#type);

    assert!(inventory.items.fill_made(&mut registry, made));
    assert_eq!(registry.get_weapons().get(made).is_some(), has_state, "{type:?}");
  }
}

#[test]
fn a_placed_item_is_a_new_one_changed_only_by_what_its_part_tells() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let items: Arc<ItemDefinitions> = items();
  let [worn, new, half, full]: [ObjectId; 4] = [RIFLE, RIFLE, AMMO, AMMO].map(|entity| item(&mut registry, entity));
  let lamp: ObjectId = create(&mut registry, "esc_lamp");
  let loaded: ObjectWeapon = ObjectWeapon {
    rounds: 7,
    ..ObjectWeapon::NEW
  };
  let worn_part: ItemPart = ItemPart {
    condition: Some(0.25),
    rounds: Some(7),
    fitted: [FLASK, BREAD].iter().flat_map(|entity| refer(entity)).collect(),
  };
  let half_part: ItemPart = ItemPart {
    rounds: Some(15),
    ..ItemPart::default()
  };

  assert!(items.fill_placed(&mut registry, worn, &worn_part));
  assert!(items.fill_placed(&mut registry, new, &ItemPart::default()));
  assert!(items.fill_placed(&mut registry, half, &half_part));
  assert!(items.fill_placed(&mut registry, full, &ItemPart::default()));
  assert!(!items.fill_placed(&mut registry, lamp, &worn_part), "it is no item");

  let get_condition = |id: ObjectId| registry.get_items().get(id).map(|it| it.condition);

  assert_eq!(
    [worn, new, half, full, lamp].map(get_condition),
    [Some(0.25), Some(1.0), Some(1.0), Some(1.0), None]
  );
  assert_eq!(registry.get_weapons().get(worn), Some(&loaded));
  assert_eq!(registry.get_weapons().get(new), Some(&ObjectWeapon::NEW));

  let fitted: Vec<(Option<&str>, Option<f32>)> = registry
    .get_children(worn)
    .iter()
    .map(|id| (registry.get_entity(*id).map(EntityName::as_str), get_condition(*id)))
    .collect();

  assert_eq!(fitted, [(Some(FLASK), Some(1.0)), (Some(BREAD), Some(1.0))], "new ones");
  assert_eq!(
    [half, full, new, lamp].map(|id| registry.get_ammo().get(id).map(|it| it.rounds)),
    [Some(15), Some(30), None, None],
    "a part adds no row that the definition does not give"
  );
  assert!(registry.get_weapons().get(lamp).is_none());
}

#[test]
fn give_rounds_boxes_rounds_by_box_size_the_last_box_holding_the_rest() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let boxes: Vec<ObjectId> = inventory
    .edit()
    .give_rounds(&mut registry, owner, &EntityName::new(AMMO), 75)
    .expect("given");
  let rounds: Vec<Option<u16>> = boxes
    .iter()
    .map(|ammo| registry.get_ammo().get(*ammo).map(|it| it.rounds))
    .collect();

  assert_eq!(rounds, vec![Some(30), Some(30), Some(15)]);
  assert!(boxes.iter().all(|ammo| registry.get_parent(*ammo) == Some(owner)));
  assert_eq!(
    inventory
      .edit()
      .give_rounds(&mut registry, owner, &EntityName::new(AMMO), 0),
    Ok(Vec::new())
  );
  assert_eq!(
    inventory
      .edit()
      .give_rounds(&mut registry, owner, &EntityName::new(RIFLE), 10),
    Err(InventoryError::NoBoxSize)
  );
}

#[test]
fn place_held_places_what_the_registry_gave() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (rifle, ammo) = (item(&mut registry, RIFLE), item(&mut registry, AMMO));

  registry.transfer(rifle, Some(owner), 0);
  registry.transfer(ammo, Some(owner), 0);

  assert_eq!(inventory.edit().place_held(&registry, owner), 2);
  assert_eq!(
    inventory.get().list_ready(&registry, owner),
    [(rifle, slot_place(PRIMARY_SLOT)), (ammo, ItemPlace::Pack)]
  );
  assert_eq!(inventory.edit().place_held(&registry, owner), 0);
}
