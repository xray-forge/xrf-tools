//! Item definitions, their defaults and the issues reported at their lines.

use xray_spawn::ClsId;
use xrf_game_config::{ConfigFile, ConfigIssue, SectionNames};
use xrf_game_contract::ItemType;
use xrf_game_definition::{DefinitionKinds, DefinitionLayer, DefinitionLoader, DefinitionSource};

use crate::item::item_category::ItemCategory;
use crate::item::item_definition::ItemDefinition;
use crate::item::item_definitions::ItemDefinitions;
use crate::item::item_gear::ItemGear;
use crate::item::item_picture::ItemPicture;
use crate::item::item_picture_place::ItemPicturePlace;
use crate::item::item_usage::ItemUsage;
use crate::item::item_uses::ItemUses;

fn read(system: &ConfigFile, definitions: &str) -> (ItemDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<ItemDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("items.ltx"),
        bytes: definitions.as_bytes().to_vec(),
      }],
    }],
  );
  let items: ItemDefinitions = ItemDefinitions::read(&mut loader, &SectionNames::of_system(Some(system)));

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
type = outfit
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
type = consumable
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
        light_color: None,
      }),
      ..ItemDefinition::new(ItemType::Outfit)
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
      ..ItemDefinition::new(ItemType::Consumable)
    }),
    "an item needs no config section"
  );
}

#[test]
fn puts_a_definition_under_the_dotted_section_its_name_stands_for() {
  let ammo: &str = "type = ammo\nweight = 0.3\ncost = 100\nbox_size = 30\n";
  let (items, issues) = read(
    &parse("[ammo_5.45x39_ap]\n[wpn_ak74]\nammo_class = ammo_5.45x39_fmj, ammo_5.45x39_ap\n[ammo_9.18]\n[ammo_9_18]\n"),
    &format!(
      "[item.ammo_5_45x39_ap]\n{ammo}[item.ammo_9_18]\n{ammo}[item.wpn_ak74]\ntype = firearm\nweight = 3\ncost = 1\n"
    ),
  );
  let mut sections: Vec<&str> = items.iter().map(|(section, _)| section).collect();

  sections.sort_unstable();

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(sections, ["ammo_5.45x39_ap", "ammo_9.18", "ammo_9_18", "wpn_ak74"]);
  assert_eq!(items.get_class("ammo_5.45x39_ap"), Some(ClsId::AmmoS));
}

#[test]
fn makes_an_item_of_its_config_sections_class_or_of_the_usual_one_of_its_type() {
  let system: ConfigFile = parse("[wpn_usp]\nclass = WP_LR300\n[lamp]\nclass = O_PHYS_S\n");
  let define = |name: &str| format!("[item.{name}]\ntype = firearm\nweight = 1\ncost = 1\n");
  let items: ItemDefinitions = read(&system, &["wpn_usp", "wpn_new", "lamp"].map(define).concat())
    .0
    .with_classes(&system);

  assert_eq!(items.get_class("wpn_usp"), Some(ClsId::WpLR300));
  assert_eq!(items.get_class("wpn_new"), Some(ClsId::WpAk74));
  assert_eq!(
    items.get_class("lamp"),
    Some(ClsId::WpAk74),
    "a prop's class makes no item"
  );
  assert_eq!(items.get_class("absent"), None);
}

#[test]
fn tells_what_is_wrong_or_odd_in_an_item_at_its_line() {
  let (_, issues) = read(
    &parse(""),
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
",
  );

  assert_eq!(
    issues,
    [
      "items.ltx:1: failure: [item.ammo] box_size: is missing, and the item is ammo",
      "items.ltx:10: failure: [item.bread] box_size: is for ammo alone, and the item is a 'consumable'",
      "items.ltx:13: failure: [item.tea] type: 'food' is none of firearm, launcher, knife, binoculars, grenade, ammo, \
       weapon_addon, outfit, helmet, artefact, detector, bolt, consumable, miscellaneous",
    ]
  );
}

#[test]
fn warns_of_item_sections_nothing_defines() {
  let system: ConfigFile = parse(
    "[medkit]\nclass = II_FOOD\n[bread]\nclass = S_FOOD\n[stalker]\nclass = AI_STL_S\n[lamp]\nclass = O_PHYS_S\n",
  );
  let bread: &str = "[item.bread]\ntype = consumable\nweight = 0.3\ncost = 10\n";
  let medkit: &str = "[item.medkit]\ntype = consumable\nweight = 0.1\ncost = 10\n";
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
