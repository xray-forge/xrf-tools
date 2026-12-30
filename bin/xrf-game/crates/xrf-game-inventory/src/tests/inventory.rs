use std::sync::Arc;

use xrf_game_attributes::AttributeSource;
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_objects::{EntityName, ObjectAmmo, ObjectId, ObjectItem, ObjectPlace, ObjectRegistry, ObjectWeapon};
use xrf_math::glam::Vec3;
use xrf_weapon::WeaponAddonKind;

use crate::inventory::inventory_config::InventoryConfig;
use crate::inventory::inventory_refusal::InventoryRefusal;
use crate::item::item_addon::ItemAddon;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_part::ItemPart;
use crate::item::item_place::ItemPlace;
use crate::item::worn_item::WornItem;
use crate::tests::fixtures::{
  AMMO, ARTEFACT, BACKPACK, BREAD, CLOSED_OUTFIT, HELMET, OUTFIT, PDA, RIFLE, RIFLE_VISUAL, SECOND_RIFLE, STATUE,
  TestInventory, actor, create, inventory, item, items, stalker,
};

const RIFLE_PLACE: ItemPlace = ItemPlace::Slot(InventoryConfig::RIFLE_SLOT);

#[test]
fn take_fills_the_slot_then_the_ruck_and_takes_the_first_in_hand() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (first, second) = (item(&mut registry, RIFLE), item(&mut registry, SECOND_RIFLE));

  assert_eq!(
    inventory.edit().take(&mut registry, owner, first),
    Ok(Some(RIFLE_PLACE))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, second),
    Ok(Some(ItemPlace::Ruck))
  );
  assert_eq!(registry.get_parent(second), Some(owner));
  assert_eq!(inventory.get().get_active_slot(owner), InventoryConfig::RIFLE_SLOT);
  assert_eq!(
    inventory.edit().take(&mut registry, owner, first),
    Err(InventoryRefusal::AlreadyThere)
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
    Err(InventoryRefusal::HeldElsewhere)
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, statue),
    Err(InventoryRefusal::CannotTake)
  );
  assert_eq!(
    inventory.edit().take(&mut registry, rifle, statue),
    Err(InventoryRefusal::NoOwner)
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
    Ok(Some(ItemPlace::Ruck))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, rifle),
    Ok(Some(RIFLE_PLACE))
  );
  assert_eq!(inventory.get().get_active_slot(owner), 0);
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
    Ok(Some(ItemPlace::Ruck))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, outfit),
    Ok(Some(ItemPlace::Slot(InventoryConfig::OUTFIT_SLOT)))
  );
  assert_eq!(inventory.get().get_active_slot(owner), 0, "an outfit is never in hand");
  assert_eq!(
    inventory.edit().take(&mut registry, owner, artefacts[1]),
    Ok(Some(ItemPlace::Belt))
  );
  assert_eq!(
    inventory
      .edit()
      .move_to(&registry, owner, artefacts[0], ItemPlace::Belt),
    Ok(())
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, artefacts[2]),
    Ok(Some(ItemPlace::Ruck))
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

  let mut worn: Vec<WornItem> = inventory.get().list_worn(&registry, owner).collect();

  worn.sort_by_key(|worn| worn.item);
  assert_eq!(
    worn,
    [
      WornItem {
        item: items[0],
        place: ItemPlace::Slot(InventoryConfig::OUTFIT_SLOT),
        share: 1.0,
      },
      WornItem {
        item: items[1],
        place: ItemPlace::Belt,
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
fn an_outfit_with_no_room_for_a_helmet_or_backpack_moves_them_to_the_ruck() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let (helmet, backpack) = (item(&mut registry, HELMET), item(&mut registry, BACKPACK));
  let (closed, open) = (item(&mut registry, CLOSED_OUTFIT), item(&mut registry, OUTFIT));

  assert_eq!(
    inventory.edit().take(&mut registry, owner, helmet),
    Ok(Some(ItemPlace::Slot(InventoryConfig::HELMET_SLOT)))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, backpack),
    Ok(Some(ItemPlace::Slot(InventoryConfig::BACKPACK_SLOT)))
  );
  assert_eq!(
    inventory.edit().take(&mut registry, owner, closed),
    Ok(Some(ItemPlace::Slot(InventoryConfig::OUTFIT_SLOT)))
  );
  assert_eq!(inventory.get().get_place(helmet), Some(ItemPlace::Ruck));
  assert_eq!(inventory.get().get_place(backpack), Some(ItemPlace::Ruck));

  // An outfit put on from the ruck moves them to the ruck in the same way.
  assert_eq!(
    inventory.edit().take(&mut registry, owner, open),
    Ok(Some(ItemPlace::Ruck))
  );
  inventory
    .edit()
    .move_to(&registry, owner, closed, ItemPlace::Ruck)
    .expect("moved");
  inventory
    .edit()
    .move_to(&registry, owner, helmet, ItemPlace::Slot(InventoryConfig::HELMET_SLOT))
    .expect("moved");
  inventory
    .edit()
    .move_to(&registry, owner, closed, ItemPlace::Slot(InventoryConfig::OUTFIT_SLOT))
    .expect("moved");

  assert_eq!(inventory.get().get_place(helmet), Some(ItemPlace::Ruck));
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
  assert_eq!(inventory.get().get_place(rifle), Some(RIFLE_PLACE));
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
    inventory.edit().move_to(&registry, owner, rifle, ItemPlace::Ruck),
    Ok(())
  );
  assert_eq!(inventory.get().get_active_slot(owner), 0);
  assert_eq!(
    inventory
      .edit()
      .move_to(&registry, owner, rifle, ItemPlace::Slot(InventoryConfig::PISTOL_SLOT)),
    Err(InventoryRefusal::SlotRefused)
  );
  assert_eq!(inventory.edit().move_to(&registry, owner, rifle, RIFLE_PLACE), Ok(()));
  assert_eq!(inventory.get().get_active_slot(owner), InventoryConfig::RIFLE_SLOT);
}

#[test]
fn activate_toggles_a_slot_in_hand() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let mut inventory: TestInventory = inventory();
  let owner: ObjectId = actor(&mut registry);
  let rifle: ObjectId = item(&mut registry, RIFLE);

  inventory.edit().take(&mut registry, owner, rifle).expect("taken");

  assert_eq!(
    inventory.edit().activate(&registry, owner, InventoryConfig::RIFLE_SLOT),
    Ok(0)
  );
  assert_eq!(
    inventory.edit().activate(&registry, owner, InventoryConfig::RIFLE_SLOT),
    Ok(InventoryConfig::RIFLE_SLOT)
  );
  assert_eq!(
    inventory
      .edit()
      .activate(&registry, owner, InventoryConfig::PISTOL_SLOT),
    Err(InventoryRefusal::CannotActivate)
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
    Err(InventoryRefusal::TooHeavy)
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
  assert_eq!(inventory.get().get_active_slot(owner), 0);
  assert_eq!(
    registry.get_records().get(rifle).map(|it| it.position),
    Some(place.position)
  );
  assert_eq!(
    inventory.edit().drop_item(&mut registry, owner, rifle, place),
    Err(InventoryRefusal::NotHeld)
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
  assert_eq!(inventory.get().get_place(rifle), Some(RIFLE_PLACE));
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
    Err(InventoryRefusal::NoItem)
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
fn a_placed_item_is_a_new_one_changed_only_by_what_its_part_tells() {
  let mut registry: ObjectRegistry = ObjectRegistry::default();
  let items: Arc<ItemDefinitions> = items();
  let [worn, new, half, full]: [ObjectId; 4] = [RIFLE, RIFLE, AMMO, AMMO].map(|entity| item(&mut registry, entity));
  let lamp: ObjectId = create(&mut registry, "esc_lamp");
  let loaded: ObjectWeapon = ObjectWeapon {
    rounds: 7,
    addon_flags: WeaponAddonKind::Scope.get_flag() | WeaponAddonKind::Silencer.get_flag(),
    ..ObjectWeapon::NEW
  };
  let worn_part: ItemPart = ItemPart {
    condition: Some(0.25),
    rounds: Some(7),
    addons: vec![ItemAddon::Scope, ItemAddon::Silencer],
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
    Err(InventoryRefusal::NoItem)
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
    inventory.get().list(&registry, owner),
    [(rifle, RIFLE_PLACE), (ammo, ItemPlace::Ruck)]
  );
  assert_eq!(inventory.edit().place_held(&registry, owner), 0);
}
