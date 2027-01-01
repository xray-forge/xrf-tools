//! Item definitions, their defaults and the issues reported at their lines.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_attributes::{AttributeModifierDefinition, AttributeName, AttributeRegistry, ModifierOperation};
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_contract::{EntityReferences, ItemType};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader, DefinitionReference, DefinitionValue};
use xrf_game_objects::EntityName;

use crate::item::item_category::ItemCategory;
use crate::item::item_container::ItemContainer;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_gear::ItemGear;
use crate::item::item_picture::ItemPicture;
use crate::item::item_picture_place::ItemPicturePlace;
use crate::slot::equip_type_definition::EquipTypeDefinition;
use crate::slot::slot_definition::SlotDefinition;
use crate::slot::slot_definitions::SlotDefinitions;
use crate::usage::item_usage::ItemUsage;
use crate::usage::item_uses::ItemUses;

/// Reads the items of `definitions`, each that of an entity of its name, and returns them with the text of each issue.
fn read(definitions: &str) -> (ItemDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = load(definitions);
  let slots: SlotDefinitions = SlotDefinitions::read(&mut loader);
  let items: ItemDefinitions = ItemDefinitions::read(
    &mut loader,
    &refer_to_all(definitions),
    &AttributeRegistry::default(),
    &slots,
  );

  (items, list_issues(loader))
}

fn load(definitions: &str) -> DefinitionLoader {
  DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<EquipTypeDefinition>()
      .with::<SlotDefinition>()
      .with::<ItemDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("items.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  )
}

fn list_issues(loader: DefinitionLoader) -> Vec<String> {
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn reads_everything_of_an_item_from_its_definition() {
  let (items, issues) = read(
    "\
[item.stalker_outfit]
type = outfit
category = outfits_medium
name = st_outfit
description = st_outfit_descr
visual = dynamics\\outfit
weight = 8
cost = 20000
equip_types = outfit
gear.modifiers.1 = { attribute = carry_weight, magnitude = 10 }
gear.power_loss = 0.1
picture.columns = 2
picture.rows = 3
picture.sheet.column = 4
picture.sheet.row = 0

[item.bread]
type = consumable
weight = 0.3
cost = 10

[item.bread.usage]
uses = 3

[equip_type.outfit]

[slot.outfit]
order = 1
takes = outfit
worn_share = full
",
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    items.get(&EntityName::new("stalker_outfit")),
    Some(&ItemDefinition {
      category: ItemCategory::OutfitsMedium,
      name: Some(String::from("st_outfit")),
      description: Some(String::from("st_outfit_descr")),
      visual: Some(String::from("dynamics\\outfit")),
      weight: 8.0,
      cost: 20_000,
      equip_types: vec![DefinitionReference::parse("outfit").expect("a name")],
      gear: ItemGear {
        modifiers: vec![AttributeModifierDefinition {
          attribute: AttributeName::new("carry_weight"),
          operation: ModifierOperation::Add,
          magnitude: 10.0,
        }],
        power_loss: Some(0.1),
      },
      picture: Some(ItemPicture {
        columns: 2,
        rows: 3,
        texture: None,
        sheet: Some(ItemPicturePlace { column: 4, row: 0 }),
        is_model_drawn: true,
        model_look: None,
        light_color: None,
      }),
      ..ItemDefinition::new(ItemType::Outfit)
    })
  );
  assert_eq!(
    items.get(&EntityName::new("bread")),
    Some(&ItemDefinition {
      weight: 0.3,
      cost: 10,
      usage: Some(ItemUsage {
        uses: ItemUses::Limited(3),
        is_removed_when_spent: true,
        sound: None,
        effects: Vec::new(),
      }),
      ..ItemDefinition::new(ItemType::Consumable)
    })
  );
}

#[test]
fn gives_an_item_to_every_entity_that_names_it() {
  let mut loader: DefinitionLoader = load("[item.bread]\ntype = consumable\nweight = 0.3\ncost = 10\n");
  let refer = |entity: &str, item: &str| {
    (
      EntityName::new(entity),
      DefinitionReference::parse(item).expect("the name of an item"),
    )
  };
  let items: ItemDefinitions = ItemDefinitions::read(
    &mut loader,
    &EntityReferences::new([
      refer("bread", "bread"),
      refer("bread.stale", "bread"),
      refer("tea", "tea"),
    ]),
    &AttributeRegistry::default(),
    &SlotDefinitions::default(),
  );

  assert_eq!(items.len(), 2, "an item nothing declares is left out");
  assert_eq!(
    items.get(&EntityName::new("bread.stale")),
    items.get(&EntityName::new("bread"))
  );
}

#[test]
fn warns_of_an_item_that_no_entity_names() {
  let mut loader: DefinitionLoader = load("[item.bread]\ntype = consumable\nweight = 0.3\ncost = 10\n");
  let items: ItemDefinitions = ItemDefinitions::read(
    &mut loader,
    &EntityReferences::new([]),
    &AttributeRegistry::default(),
    &SlotDefinitions::default(),
  );

  assert!(items.is_empty());
  assert_eq!(
    list_issues(loader),
    ["items.ltx:1: warning: [item.bread]: is named by no entity, so nothing in the game is made with it"]
  );
}

#[test]
fn reads_the_slots_and_the_room_inside_an_item() {
  let (items, issues) = read(
    "\
[equip_type.food]

[slot.pouch]
order = 1
takes = food
is_quick_access = true

[item.bag]
type = miscellaneous
weight = 1
cost = 1
slots.pouch = 2
container.max_weight = 12.5

[item.rag]
type = miscellaneous
weight = 1
cost = 1
equip_types = food
",
  );
  let get = |name: &str| items.get(&EntityName::new(name)).expect("an item");

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(get("bag").slots.get("pouch"), Some(&2));
  assert_eq!(get("bag").container, Some(ItemContainer { max_weight: 12.5 }));
  assert!(get("bag").is_holder());
  assert!(!get("rag").is_holder());

  let (_, issues) = read(
    "\
[equip_type.food]

[slot.pouch]
order = 1
takes = food

[item.bag]
type = miscellaneous
weight = 1
cost = 1
slots.pouch = 0
slots.punch = 1
container.max_weight = 0
",
  );

  assert_eq!(issues.len(), 3, "{issues:?}");
}

#[test]
fn tells_what_is_wrong_or_odd_in_an_item_at_its_line() {
  let (_, issues) = read(
    "\
[item.ammo]
type = ammo
weight = 0.3
cost = 1

[item.bread]
type = consumable
weight = 0.3
cost = 1
box_size = 2

[item.tea]
type = food
weight = 0.3
cost = 1

[item.outfit]
type = outfit
weight = 1
cost = 1
gear.modifiers.1.attribute = carry_wait
gear.modifiers.1.magnitude = 1
gear.modifiers.2.attribute = health
gear.modifiers.2.magnitude = 1
",
  );

  assert_eq!(
    issues,
    [
      "items.ltx:1: failure: [item.ammo] box_size: is missing, and the item is ammo",
      "items.ltx:10: failure: [item.bread] box_size: is for ammo alone, and the item is a 'consumable'",
      "items.ltx:13: failure: [item.tea] type: 'food' is none of firearm, launcher, knife, binoculars, grenade, ammo, \
       attachment, outfit, helmet, artefact, detector, bolt, consumable, miscellaneous",
      "items.ltx:21: failure: [item.outfit] gear.modifiers.1.attribute: 'carry_wait' is no attribute of this game",
      "items.ltx:23: failure: [item.outfit] gear.modifiers.2.attribute: is a value no system reads modifiers of: \
       only the changes of an effect may name it",
    ]
  );
}

#[test]
fn refuses_to_show_a_slot_that_the_item_lacks_or_that_another_mount_shows() {
  let (_, issues) = read(
    "\
[equip_type.scope]

[slot.scope_mount]
order = 1
takes = scope

[slot.rail]
order = 2
takes = scope

[item.rifle]
type = firearm
weight = 1
cost = 1
slots.scope_mount = 1
mounts.1.slot = scope_mount
mounts.2.slot = rail
mounts.3.slot = scope_mount

[item.scope]
type = attachment
weight = 1
cost = 1
equip_types = scope
",
  );

  assert_eq!(
    issues,
    [
      "items.ltx:17: failure: [item.rifle] mounts.2.slot: names 'rail', of which the item has no place in `slots`",
      "items.ltx:18: failure: [item.rifle] mounts.3.slot: names 'scope_mount', which another mount shows",
    ]
  );
}
