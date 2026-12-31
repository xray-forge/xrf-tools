//! Slots and equip types as their definitions give them, and the items and creatures that name them.

use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_contract::fixtures::reference_fixtures::refer_to_all;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_objects::EntityName;

use crate::creature::creature_inventory_definition::CreatureInventoryDefinition;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::slot::equip_type_definition::EquipTypeDefinition;
use crate::slot::slot_definition::SlotDefinition;
use crate::slot::slot_definitions::SlotDefinitions;
use crate::worn::worn_share::WornShare;

/// Definitions of a file, with the text of each issue.
struct Loaded {
  slots: SlotDefinitions,
  items: ItemDefinitions,
  creatures: BTreeMap<String, Arc<CreatureInventoryDefinition>>,
  issues: Vec<String>,
}

fn load(definitions: &str) -> Loaded {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<EquipTypeDefinition>()
      .with::<SlotDefinition>()
      .with::<ItemDefinition>()
      .with::<CreatureInventoryDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("slots.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  );
  let slots: SlotDefinitions = SlotDefinitions::read(&mut loader);

  Loaded {
    items: ItemDefinitions::read(
      &mut loader,
      &refer_to_all(definitions),
      &AttributeRegistry::default(),
      &slots,
    ),
    creatures: loader.read_shared(),
    slots,
    issues: loader.finish().iter().map(ToString::to_string).collect(),
  }
}

#[test]
fn reads_the_slots_of_a_mod_in_their_order_with_who_has_them_and_what_fits() {
  let Loaded {
    slots,
    items,
    creatures,
    issues,
  } = load(
    "\
[equip_type.wrist_pda]
[equip_type.plate]
[equip_type.carrier]

[slot.plates]
order = 20
takes = plate
worn_share = condition

[slot.wrist]
order = 10
takes = wrist_pda, plate
fills_from = wrist_pda
is_drawn = true
is_kept_on_drop = true
is_refilled = true

[slot.body]
order = 10
takes = carrier
worn_share = full

[creature_inventory.actor]
max_weight = 50
slots.wrist = 2
slots.body = 1
slots.plates = 0

[item.carrier]
type = miscellaneous
weight = 4
cost = 1
equip_types = carrier
grants.plates = 2
closes = wrist
",
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    slots
      .iter()
      .filter_map(|(id, _)| slots.get_name(id))
      .collect::<Vec<&str>>(),
    ["body", "wrist", "plates"]
  );

  let wrist: &SlotDefinition = slots.find("wrist").and_then(|id| slots.get(id)).expect("the slot");

  assert_eq!(wrist.takes.len(), 2);
  assert_eq!(wrist.fills_from[0].get_name(), "wrist_pda");
  assert!(wrist.is_drawn && wrist.is_kept_on_drop && wrist.is_refilled);
  assert_eq!(wrist.worn_share, None);
  assert_eq!(
    slots
      .iter()
      .map(|(_, slot)| slot.worn_share)
      .collect::<Vec<Option<WornShare>>>(),
    [Some(WornShare::Full), None, Some(WornShare::Condition)]
  );
  assert_eq!(
    creatures["actor"].slots.iter().collect::<Vec<(&str, &u32)>>(),
    [("body", &1), ("plates", &0), ("wrist", &2)]
  );

  let carrier: &ItemDefinition = items.get(&EntityName::new("carrier")).expect("the item");

  assert_eq!(carrier.equip_types[0].get_name(), "carrier");
  assert_eq!(carrier.grants.get("plates"), Some(&2));
  assert_eq!(carrier.closes[0].get_name(), "wrist");
}

#[test]
fn refuses_names_that_nothing_declares_and_slots_that_take_nothing_or_fill_from_what_they_do_not_take() {
  let Loaded { issues, .. } = load(
    "\
[equip_type.rifle]
[equip_type.pistol]

[slot.primary]
order = 10
takes = rifle
fills_from = rifle, pistol

[slot.empty]
order = 20

[creature_inventory.actor]
max_weight = 50
slots.primry = 1

[item.wpn_pm]
type = firearm
weight = 1
cost = 1
equip_types = pistol
grants.belt = 1
closes = helmet
",
  );

  assert_eq!(
    issues,
    [
      "slots.ltx:7: failure: [slot.primary] fills_from: names 'pistol', which the slot does not take",
      "slots.ltx:9: failure: [slot.empty] takes: is missing, so no item fits the slot",
      "slots.ltx:14: failure: [creature_inventory.actor] slots.primry: nothing declares [slot.primry]; did you mean \
       'primary'?",
      "slots.ltx:21: failure: [item.wpn_pm] grants.belt: nothing declares [slot.belt]",
      "slots.ltx:22: failure: [item.wpn_pm] closes: nothing declares [slot.helmet]",
    ]
  );
}

#[test]
fn warns_of_a_slot_in_an_item_that_nothing_fits_and_of_a_plate_that_takes_its_carrier_off() {
  let issues: Vec<String> = load(
    "\
[equip_type.outfit]
[equip_type.armor_plate]
[equip_type.medical]

[slot.outfit]
order = 1
takes = outfit
worn_share = full

[slot.plate]
order = 2
takes = armor_plate
worn_share = full

[slot.pouch]
order = 3
takes = medical

[item.plate_carrier]
type = outfit
weight = 1
cost = 1
equip_types = outfit
slots.plate = 1
slots.pouch = 1

[item.ceramic_plate]
type = miscellaneous
weight = 1
cost = 1
equip_types = armor_plate
closes = outfit
",
  )
  .issues;

  assert_eq!(
    issues,
    [
      "slots.ltx:19: warning: [item.plate_carrier]: has the slot 'pouch', which no item fits",
      "slots.ltx:27: warning: [item.ceramic_plate]: closes 'outfit', so its wearer takes off 'plate_carrier' as soon as \
       it is in there",
    ]
  );
}

#[test]
fn warns_of_an_equip_type_that_no_slot_takes_while_the_slots_are_whole() {
  const ITEM: &str = "\
[equip_type.rifle]
[equip_type.compact]

[item.wpn_sawed_off]
type = firearm
weight = 1
cost = 1
equip_types = rifle, compact
";

  assert_eq!(
    load(&format!("{ITEM}\n[slot.primary]\norder = 10\ntakes = rifle\n")).issues,
    ["slots.ltx:4: warning: [item.wpn_sawed_off]: has the equip type 'compact', which no slot takes"]
  );
  // The slot that lacks its order is refused, which says nothing of what fits it.
  assert_eq!(
    load(&format!("{ITEM}\n[slot.primary]\ntakes = rifle, compact\n")).issues,
    ["slots.ltx:10: failure: [slot.primary] order: is missing"]
  );
}

#[test]
fn refuses_a_key_for_a_slot_never_in_hand_and_an_item_that_changes_the_slot_it_is_worn_in() {
  const SLOTS: &str = "\
[equip_type.plate]
[equip_type.pouch]

[slot.vest]
order = 10
takes = plate
worn_share = full

[slot.pocket]
order = 20
takes = pouch
";
  let item = |fields: &str| format!("{SLOTS}\n[item.kit]\ntype = miscellaneous\nweight = 1\ncost = 1\n{fields}");

  assert_eq!(
    load(&format!("{SLOTS}is_refilled = true\n")).issues,
    ["slots.ltx:12: failure: [slot.pocket] is_refilled: needs an equip type in 'fills_from' to refill from"]
  );
  assert_eq!(
    load(&item("equip_types = plate\ncloses = pocket, vest\n")).issues,
    ["slots.ltx:18: failure: [item.kit] closes: names 'vest', which the item is worn in"]
  );
  assert_eq!(
    load(&item("equip_types = pouch\ngrants.vest = 1\n")).issues,
    ["slots.ltx:13: warning: [item.kit]: has `gear`, `grants` or `closes` and is worn in no slot, so they do nothing"]
  );
  assert_eq!(
    load(&item("equip_types = pouch\ngear.power_loss = 1\n")).issues,
    ["slots.ltx:13: warning: [item.kit]: has `gear`, `grants` or `closes` and is worn in no slot, so they do nothing"]
  );
  assert_eq!(
    load(&item("equip_types = plate\ngrants.vest = 1\n")).issues,
    ["slots.ltx:18: failure: [item.kit] grants.vest: makes room where the item itself is worn"]
  );
  assert_eq!(
    load(&item("equip_types = plate, pouch\ngrants.pocket = 1\n")).issues,
    Vec::<String>::new()
  );
}

#[test]
fn a_slot_is_never_named_by_a_word_that_commands_take_for_no_slot() {
  let Loaded { issues, .. } =
    load("[equip_type.bag]\n[slot.pack]\norder = 1\ntakes = bag\n[slot.none]\norder = 2\ntakes = bag\n");

  assert_eq!(
    issues,
    [
      "slots.ltx:2: failure: [slot.pack]: has a name that commands take for no slot",
      "slots.ltx:5: failure: [slot.none]: has a name that commands take for no slot",
    ]
  );
}
