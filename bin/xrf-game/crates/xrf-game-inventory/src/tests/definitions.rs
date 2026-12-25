//! The item table: definitions put under the sections they define, what an item says by them alone, and what is wrong
//! or odd in one told at its line.

use xrf_game_config::{ConfigFile, ConfigIssue};
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_spawn::ClsId;

use crate::item::item_category::ItemCategory;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_gear::ItemGear;
use crate::item::item_picture::ItemPicture;
use crate::item::item_picture_place::ItemPicturePlace;
use crate::item::item_usage::ItemUsage;
use crate::item::item_uses::ItemUses;

/// Reads `definitions` for the sections of `system`, answering the items and each issue as it is shown.
fn read(system: &ConfigFile, definitions: &str) -> (ItemDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("items.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
  }]);
  let items: ItemDefinitions = ItemDefinitions::read(&mut loader, Some(system));

  (items, loader.finish().iter().map(ToString::to_string).collect())
}

fn parse(system: &str) -> ConfigFile {
  ConfigFile::parse("system.ltx", system).expect("parsed")
}

#[test]
fn reads_everything_of_an_item_from_its_definition() {
  let (items, issues) = read(
    &parse("[stalker_outfit]\nclass = E_STLK\ninv_weight = 80\n"),
    "\
[item.stalker_outfit]
class = E_STLK
category = outfits_medium
name = st_outfit
description = st_outfit_descr
visual = dynamics\\outfit
weight = 8
cost = 20000
slot = 7
is_ruck_default = false
gear.belt_width = 3
gear.carry_weight = 10
gear.power_loss = 0.1
gear.is_helmet_allowed = false
picture.columns = 2
picture.rows = 3
picture.sheet.column = 4
picture.sheet.row = 0

[item.bread]
class = S_FOOD
weight = 0.3
cost = 10

[item.bread.usage]
uses = 3
",
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    items.get("stalker_outfit"),
    Some(&ItemDefinition {
      category: ItemCategory::OutfitsMedium,
      name: Some(String::from("st_outfit")),
      description: Some(String::from("st_outfit_descr")),
      visual: Some(String::from("dynamics\\outfit")),
      weight: 8.0,
      cost: 20_000,
      slot: Some(7),
      is_ruck_default: false,
      gear: ItemGear {
        belt_width: 3,
        carry_weight: 10.0,
        power_loss: 0.1,
        is_helmet_allowed: false,
        ..ItemGear::default()
      },
      picture: Some(ItemPicture {
        columns: 2,
        rows: 3,
        texture: None,
        sheet: Some(ItemPicturePlace { column: 4, row: 0 }),
        is_model_drawn: true,
        model_look: None,
      }),
      ..ItemDefinition::new(ClsId::EStlk)
    })
  );
  assert_eq!(
    items.get("bread"),
    Some(&ItemDefinition {
      weight: 0.3,
      cost: 10,
      usage: Some(ItemUsage {
        uses: ItemUses::Limited(3),
        is_removed_when_spent: true,
        sound: None,
        effects: Vec::new(),
      }),
      ..ItemDefinition::new(ClsId::SFood)
    }),
    "an item needs no config section"
  );
}

#[test]
fn puts_a_definition_under_the_dotted_section_its_name_stands_for() {
  let ammo: &str = "class = AMMO_S\nweight = 0.3\ncost = 100\nbox_size = 30\n";
  let (items, issues) = read(
    &parse("[ammo_5.45x39_ap]\n[wpn_ak74]\nammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap\n[ammo_9.18]\n[ammo_9_18]\n"),
    &format!(
      "[item.ammo_5_45x39_ap]\n{ammo}[item.ammo_9_18]\n{ammo}[item.wpn_ak74]\nclass = WP_AK74\nweight = 3\ncost = 1\n"
    ),
  );
  let mut sections: Vec<&str> = items.iter().map(|(section, _)| section).collect();

  sections.sort_unstable();

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(sections, ["ammo_5.45x39_ap", "ammo_9.18", "ammo_9_18", "wpn_ak74"]);
  assert_eq!(items.get_class("ammo_5.45x39_ap"), Some(&ClsId::AmmoS));
  assert_eq!(
    items.get_ammo_classes("wpn_ak74"),
    ["ammo_5.45x39_fmj", "ammo_5.45x39_ap"]
  );
  assert!(items.get_ammo_classes("ammo_9.18").is_empty());
}

#[test]
fn tells_what_is_wrong_or_odd_in_an_item_at_its_line() {
  let (_, issues) = read(
    &parse(""),
    "\
[item.ammo]
class = AMMO_S
weight = 0.3
cost = 1

[item.bread]
class = S_FOOD
weight = 0.3
cost = 1
box_size = 2

[item.tea]
class = II_FOOD
weight = 0.3
cost = 1

[item.wpn_ak47]
class = WP_AK74
weight = 3
cost = 1
",
  );

  assert_eq!(
    issues,
    [
      "items.ltx:1: failure: [item.ammo] box_size: is missing, and AMMO_S is ammo",
      "items.ltx:10: failure: [item.bread] box_size: is for ammo alone, and S_FOOD is none",
      "items.ltx:13: failure: [item.tea] class: 'II_FOOD' is no class of item; did you mean 'S_FOOD'?",
      "items.ltx:17: warning: [item.wpn_ak47]: is a weapon no config section says the fire of, so it has none",
    ]
  );
}

#[test]
fn warns_of_item_sections_nothing_defines() {
  let system: ConfigFile = parse(
    "[medkit]\nclass = II_FOOD\n[bread]\nclass = S_FOOD\n[stalker]\nclass = AI_STL_S\n[lamp]\nclass = O_PHYS_S\n",
  );
  let bread: &str = "[item.bread]\nclass = S_FOOD\nweight = 0.3\ncost = 10\n";
  let medkit: &str = "[item.medkit]\nclass = S_FOOD\nweight = 0.1\ncost = 10\n";
  let warning: ConfigIssue = read(&system, bread).0.check_sections(&system).expect("a warning");

  assert_eq!(warning.section.as_deref(), Some("medkit"));
  assert_eq!(
    warning.message,
    "has no item definition, as 1 of the 2 item sections have none, so a game makes nothing of them"
  );
  assert_eq!(
    read(&system, &format!("{bread}{medkit}")).0.check_sections(&system),
    None
  );
}
