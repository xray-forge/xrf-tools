//! Slots that X-Ray numbers and its belt, written as definitions for the items of a tree.

use xray_gamemtl::GameMtlVersion;
use xrf_game_config::ConfigFile;

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[actor]
class = S_ACTOR

[stalker]
class = AI_STL_S

[ammo_9x18]
class = AMMO_S
box_size = 20

[wpn_hud]
item_visual = hud.ogf

[wpn_pm]
class = W_PM
hud = wpn_hud
ammo_class = ammo_9x18
slot = 1
default_to_ruck = false

[wpn_ak74]
class = W_AK74
hud = wpn_hud
ammo_class = ammo_9x18
slot = 2
default_to_ruck = false

[device_pda]
class = D_PDA
slot = 7
default_to_ruck = false

[stalker_outfit]
class = E_STLK
slot = 6
default_to_ruck = false
artefact_count = 2
backpack_avaliable = false
helmet_avaliable = false

[helm]
class = E_HLMET
slot = 11

[helm_worn]
class = E_HLMET
slot = 11
default_to_ruck = false

[device_flare]
class = II_BOLT
slot = 11

[af_medusa]
class = ARTEFACT
belt = true
";

/// Imports [`SYSTEM`] with `more`, as a tree of `game`.
fn import(more: &str, game: GameMtlVersion) -> XrayDefinitionImport {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", &format!("{SYSTEM}{more}")).expect("the config"),
    &XrayConfigFiles {
      game: Some(game),
      ..XrayConfigFiles::default()
    },
    None,
  )
  .expect("imported");

  assert_eq!(import.issues.count_failures(), 0, "{:?}", import.issues);

  import
}

fn read(import: &XrayDefinitionImport, path: &str) -> String {
  import
    .files
    .iter()
    .find(|file| file.path == path)
    .map(|file| file.text.replace("\r\n", "\n"))
    .expect("the file")
}

/// Returns the lines of `text` that are about slots.
fn list_lines(text: &str) -> Vec<&str> {
  text
    .lines()
    .filter(|line| {
      ["[", "equip_types", "grants", "closes", "slots"]
        .iter()
        .any(|start| line.starts_with(start))
    })
    .collect()
}

#[test]
fn writes_the_slots_that_items_fit_as_call_of_pripyat_has_them() {
  let import: XrayDefinitionImport = import("", GameMtlVersion::CallOfPripyat);

  assert_eq!(
    read(&import, "equipment/slots.ltx"),
    "\
[equip_type.pistol]

[equip_type.rifle]

[equip_type.outfit]

[equip_type.helmet]

[equip_type.artefact]

[slot.sidearm]
order = 10
takes = pistol, rifle
fills_from = pistol
is_drawn = true

[slot.primary]
order = 20
takes = pistol, rifle
fills_from = rifle
is_drawn = true

[slot.outfit]
order = 80
takes = outfit
fills_from = outfit
worn_share = full

[slot.helmet]
order = 90
takes = helmet
fills_from = helmet
worn_share = full

[slot.belt]
order = 120
takes = artefact
worn_share = condition

[input_action.wpn_2]
slots = sidearm

[input_action.wpn_3]
slots = primary
"
  );
  assert_eq!(
    list_lines(&read(&import, "items/outfits.ltx")),
    [
      "[item.stalker_outfit]",
      "equip_types = outfit",
      "grants.belt = 2",
      "closes = helmet",
      "[item.helm]",
      "equip_types = helmet",
      "[item.helm_worn]",
      "equip_types = helmet",
    ],
    "no slot is closed that is not written"
  );
  assert_eq!(
    list_lines(&read(&import, "creatures/inventories.ltx")),
    [
      "[creature_inventory.actor]",
      "slots.sidearm = 1",
      "slots.primary = 1",
      "slots.outfit = 1",
      "slots.helmet = 1",
      "slots.belt = 0",
      "[creature_inventory.stalker]",
      "slots.sidearm = 1",
      "slots.primary = 1",
      "slots.helmet = 1",
    ]
  );
  assert!(
    import.notes.iter().any(|note| {
      note.to_string()
        == "[helm] default_to_ruck: keeps it out of its slot when taken, but 'helmet' fills with every helmet, so it \
            goes there too"
    }),
    "{:?}",
    import.notes
  );
}

#[test]
fn gives_shadow_of_chernobyl_its_own_slots_and_a_belt_of_its_own() {
  let import: XrayDefinitionImport = import(
    "\n[inventory]\nmax_weight = 50\nmax_belt = 4\nslot_persistent_1 = false\nslot_persistent_2 = true\n\
     slot_persistent_4 = true\n",
    GameMtlVersion::ShadowOfChernobyl,
  );
  let slots: String = read(&import, "equipment/slots.ltx");

  // Its config has two slots, as the third is missing, so a rifle, an outfit and a helmet fit none. What can be taken
  // in hand is told by X-Ray's code.
  assert_eq!(
    list_lines(&slots),
    [
      "[equip_type.pistol]",
      "[equip_type.artefact]",
      "[slot.sidearm]",
      "[slot.belt]",
      "[input_action.wpn_2]",
      "slots = sidearm"
    ]
  );
  assert!(
    slots.contains("order = 10\ntakes = pistol\nfills_from = pistol\nis_drawn = true\nis_kept_on_drop = true\n"),
    "{slots}"
  );
  assert_eq!(
    list_lines(&read(&import, "creatures/inventories.ltx")),
    [
      "[creature_inventory.actor]",
      "slots.sidearm = 1",
      "slots.belt = 4",
      "[creature_inventory.stalker]",
      "slots.sidearm = 1",
    ]
  );
  assert_eq!(
    list_lines(&read(&import, "items/outfits.ltx")),
    ["[item.stalker_outfit]", "[item.helm]", "[item.helm_worn]"]
  );
}

#[test]
fn takes_an_unsaid_flag_as_off_and_no_more_artefacts_than_an_outfit_can_hold() {
  let import: XrayDefinitionImport = import(
    "\n[inventory]\nmax_weight = 50\nslot_persistent_1 = false\nslot_persistent_2 = false\n\
     slot_persistent_3 = false\nslot_active_3 = true\n\n[exo_outfit]\nclass = E_STLK\nslot = 6\nartefact_count = 9\n",
    GameMtlVersion::CallOfPripyat,
  );
  let slots: String = read(&import, "equipment/slots.ltx");

  assert!(
    slots.contains("[slot.sidearm]\norder = 10\ntakes = pistol, rifle\nfills_from = pistol\n\n"),
    "{slots}"
  );
  assert!(slots.contains("fills_from = rifle\nis_drawn = true\n"), "{slots}");
  assert!(read(&import, "items/outfits.ltx").contains("grants.belt = 5\n"));
}

#[test]
fn fills_every_slot_of_shadow_of_chernobyl_and_gives_its_belt_five_places_unless_told() {
  // It prefers the pack and is alone in its slot.
  let import: XrayDefinitionImport = import(
    "\n[device_binoculars]\nclass = D_PDA\nslot = 4\ndefault_to_ruck = true\nbelt = true\n",
    GameMtlVersion::ShadowOfChernobyl,
  );

  assert!(
    read(&import, "equipment/slots.ltx").contains("takes = binoculars\nfills_from = binoculars\n"),
    "{}",
    read(&import, "equipment/slots.ltx")
  );
  assert!(read(&import, "creatures/inventories.ltx").contains("slots.belt = 5\n"));
  assert!(
    read(&import, "items/miscellaneous.ltx").contains("equip_types = binoculars, artefact\n"),
    "it fits its slot and the belt"
  );
}

#[test]
fn keeps_pistols_and_rifles_of_clear_sky_apart_and_lets_its_outfits_widen_the_belt() {
  let import: XrayDefinitionImport = import("\n[backpack]\nclass = II_ATTCH\nslot = 12\n", GameMtlVersion::ClearSky);
  let slots: String = read(&import, "equipment/slots.ltx");

  assert!(
    slots.contains("takes = pistol\n") && slots.contains("takes = rifle\n"),
    "{slots}"
  );
  // Its only backpack is not put on when taken.
  assert!(slots.contains("takes = backpack\nworn_share = full\n"), "{slots}");
  assert!(read(&import, "items/outfits.ltx").contains("grants.belt = 2\n"));
  assert!(read(&import, "items/outfits.ltx").contains("closes = helmet, backpack\n"));
}

#[test]
fn notes_the_slots_that_become_none_with_the_items_that_name_them() {
  let import: XrayDefinitionImport = import(
    "\n[device_note]\nclass = D_PDA\nslot = 7\n",
    GameMtlVersion::CallOfPripyat,
  );

  assert_eq!(
    import
      .notes
      .iter()
      .map(ToString::to_string)
      .filter(|note| note.contains("becomes none"))
      .collect::<Vec<String>>(),
    [
      "[device_pda] slot: slot 8, counted from 1, becomes none here, so 2 items that name it are kept in the pack",
      "[device_flare] slot: slot 12, counted from 1, becomes none here, so one item that names it is kept in the pack",
    ]
  );
}

#[test]
fn a_thrown_grenade_is_the_only_item_whose_slot_is_refilled() {
  const GRENADE: &str = "\n[grenade_f1]\nclass = G_F1\nslot = 3\ndefault_to_ruck = false\n";
  let slots: String = read(&import(GRENADE, GameMtlVersion::CallOfPripyat), "equipment/slots.ltx");

  assert!(
    slots.contains("fills_from = grenade\nis_drawn = true\nis_refilled = true\n"),
    "{slots}"
  );
  assert_eq!(slots.matches("is_refilled").count(), 1);
}
