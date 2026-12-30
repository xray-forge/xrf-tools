use std::path::PathBuf;

use xray_chunk::ChunkWriter;
use xray_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_game_config::ConfigFile;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[wpn_ak74]
$spawn = weapons\\ak74
class = W_AK74
kind = w_rifle
inv_name = st_ak74
description = st_ak74_descr
visual = weapons\\ak74.ogf
inv_weight = 3.2
cost = 9000.5
slot = 2
default_to_ruck = off
inv_grid_x = 0
inv_grid_y = 4
inv_grid_width = 5
inv_grid_height = 2

[wpn_ak74_worn]
$spawn = weapons\\ak74_worn
class = WP_AK74
parent_section = wpn_ak74
inv_weight = 3
cost = 10
slot = -1
default_to_ruck = false

[ammo_5.45x39_ap]
$spawn = ammo\\ap
class = AMMO_S
inv_weight = 0.33
cost = 300
box_size = 30
inv_grid_width = 1
inv_grid_height = 1
inv_icon = ui\\ap
inv_icon_render = none

[ammo_5_45x39_ap]
class = AMMO_S

[ammo_base]
class = AMMO_S

[stalker_outfit]
class = E_STLK
kind = o_medium
inv_weight = 8
cost = 20000
slot = 6
additional_inventory_weight = 10
additional_inventory_weight2 = 5
artefact_count = 3
helmet_avaliable = false
power_loss = -0.05
health_restore_speed = 0.0003

[helmet]
class = E_HLMET
slot = 11
power_loss = 0.9
additional_inventory_weight = 1
power_restore_speed = 0.001

[backpack]
class = II_ATTCH
slot = 12
additional_inventory_weight = 4
power_restore_speed = 0.002
health_restore_speed = 0.1

[af_medusa]
class = ARTEFACT
slot = -2
belt = true
default_to_ruck = false
additional_inventory_weight = 2
health_restore_speed = 0
bleeding_restore_speed = 0.002
power_restore_speed = 0.001
satiety_restore_speed = 0.1
radiation_restore_speed = -0.004
hit_absorbation_sect = AF_Medusa_Absorbation
power_loss = 0.5
quest_item = true
can_take = false
can_trade = false
$inventory_icon = false
inv_grid_width = 1
inv_grid_height = 1

[af_fireball]
class = ARTEFACT
inv_grid_width = 1
inv_grid_height = 1
inv_icon = ui\\fireball
trail_light_color = 0.9,0.4,0.2

[af_medusa_absorbation]
burn_immunity = 0.02
wound_immunity = 0
telepatic_immunity = 0.01

[esc_lamp]
class = O_PHYS_S
";

#[test]
fn writes_what_every_item_section_says_a_file_for_each_group_of_types() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", SYSTEM).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");
  let files: Vec<(&str, usize, String)> = import
    .files
    .iter()
    .filter(|file| file.path.starts_with("items/"))
    .map(|file| (file.path.as_str(), file.definitions, file.text.replace("\r\n", "\n")))
    .collect();

  assert_eq!(
    files,
    [
      (
        "items/ammo.ltx",
        2,
        String::from(
          "\
[item.ammo_5_45x39_ap]
type = ammo
category = ammo
weight = 0.33
cost = 300
box_size = 30
picture.columns = 1
picture.rows = 1
picture.texture = ui\\ap
picture.is_model_drawn = false

[item.ammo_base]
type = ammo
category = ammo
is_listed = false
weight = 0
cost = 0
box_size = 1
"
        )
      ),
      (
        "items/artefacts.ltx",
        2,
        String::from(
          "\
[item.af_medusa]
type = artefact
category = quest
is_listed = false
weight = 0
cost = 0
equip_types = artefact
can_take = false
can_trade = false
is_quest = true
gear.modifiers.1 = { attribute = carry_weight, magnitude = 2 }
gear.modifiers.2 = { attribute = wounds_healing, magnitude = 0.002 }
gear.modifiers.3 = { attribute = power_restore, magnitude = 0.001 }
gear.modifiers.4 = { attribute = satiety_restore, magnitude = 0.1 }
gear.modifiers.5 = { attribute = radiation_gain, magnitude = -0.004 }
gear.modifiers.6 = { attribute = protection_burn, magnitude = 0.02 }
gear.modifiers.7 = { attribute = protection_psychic, magnitude = 0.01 }

[item.af_fireball]
type = artefact
category = artefacts
is_listed = false
weight = 0
cost = 0
picture.columns = 1
picture.rows = 1
picture.texture = ui\\fireball
picture.light_color = 0.9, 0.4, 0.2
"
        )
      ),
      (
        "items/miscellaneous.ltx",
        1,
        String::from(
          "\
[item.backpack]
type = miscellaneous
category = miscellaneous
is_listed = false
weight = 0
cost = 0
equip_types = backpack
gear.modifiers.1 = { attribute = carry_weight, magnitude = 4 }
gear.modifiers.2 = { attribute = power_restore, magnitude = 0.002 }
gear.power_loss = 1
"
        )
      ),
      (
        "items/outfits.ltx",
        2,
        String::from(
          "\
[item.stalker_outfit]
type = outfit
category = outfits_medium
is_listed = false
weight = 8
cost = 20000
equip_types = outfit
gear.modifiers.1 = { attribute = carry_weight, magnitude = 10 }
gear.modifiers.2 = { attribute = health_restore, magnitude = 0.0003 }
gear.power_loss = 0.0001
grants.belt = 3
closes = helmet

[item.helmet]
type = helmet
category = helmets
is_listed = false
weight = 0
cost = 0
equip_types = helmet
gear.modifiers.1 = { attribute = power_restore, magnitude = 0.001 }
gear.power_loss = 0.9
"
        )
      ),
      (
        "items/weapons.ltx",
        2,
        String::from(
          "\
[item.wpn_ak74]
type = firearm
category = rifles
name = st_ak74
description = st_ak74_descr
visual = weapons\\ak74.ogf
weight = 3.2
cost = 9000
equip_types = rifle
hidden_nodes = wpn_scope, wpn_silencer, wpn_launcher, wpn_grenade_launcher
picture.columns = 5
picture.rows = 2
picture.sheet.column = 0
picture.sheet.row = 4

[item.wpn_ak74_worn]
type = firearm
category = rifles
is_listed = false
weight = 3
cost = 10
hidden_nodes = wpn_scope, wpn_silencer, wpn_launcher, wpn_grenade_launcher
"
        )
      ),
    ]
  );
  assert_eq!(
    import
      .notes
      .iter()
      .filter(|note| {
        ["ammo_5_45x39_ap", "ammo_base", "af_medusa"].contains(&note.section.as_str())
          || note.key.as_deref() == Some("additional_inventory_weight2")
      })
      .map(ToString::to_string)
      .collect::<Vec<String>>(),
    [
      "[ammo_5_45x39_ap]: takes the same name as [ammo_5.45x39_ap], so it is defined as that one",
      "[ammo_base] box_size: gives a box no rounds, so it is written with one",
      "[stalker_outfit] additional_inventory_weight2: is another weight for stalkers, who get that of the actor",
      "[af_medusa] slot: -2 is no slot, so the item fits none",
      "[af_medusa]: nothing is imported of power_loss",
    ]
  );
}

#[test]
fn notes_every_key_that_nothing_reads_once() {
  let import: XrayDefinitionImport = XrayDefinitionImport::read(
    &ConfigFile::parse(
      "system.ltx",
      "\
[af_medusa]
$prefetch = 8
class = ARTEFACT
cform = skeleton
script_binding = bind.artefact
inv_weight = 0.5
af_rank = 1
jump_height = 1

[af_fireball]
class = ARTEFACT
inv_weight = 0.5
af_rank = 2
radius = 2
",
    )
    .expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported");

  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[af_medusa]: nothing is imported of af_rank (2 sections), jump_height",
      "[af_fireball]: nothing is imported of radius",
    ]
  );
}

/// Returns the modifiers of an artefact with the `amounts`, imported from a tree whose material library is `library`,
/// and the notes of the import.
fn import_absorption(name: &str, amounts: &str, library: Option<GameMtlFile>) -> (Vec<String>, Vec<String>) {
  let system: String = format!(
    "[af_fire]\nclass = ARTEFACT\nhit_absorbation_sect = af_fire_absorbation\n\n[af_fire_absorbation]\n{amounts}"
  );
  let mut files: Vec<(&str, Vec<u8>)> = vec![("configs/system.ltx", system.into_bytes())];

  if let Some(library) = library {
    let mut writer: ChunkWriter = ChunkWriter::new();

    library.write(&mut writer).expect("the library is written");
    files.push((GameMtlFile::FILE_NAME, writer.buffer));
  }

  let root: PathBuf = GeneratedTree::fill(&format!("definition-import/absorption-{name}"), &files).expect("the tree");
  let project: LtxProject = LtxProject::open_at_roots_opt(
    &XrayRoots::one(root, XrayMountMode::Auto),
    Some("configs"),
    LtxProjectOptions::default(),
  )
  .expect("the project opens");
  let system: ConfigFile = ConfigFile::of_resolution("system.ltx", project.system_ltx().expect("resolved"));
  let import: XrayDefinitionImport = XrayDefinitionImport::read_tree(&project, &system, None).expect("imported");

  let modifiers: Vec<String> = import
    .files
    .iter()
    .find(|file| file.path == "items/artefacts.ltx")
    .expect("the artefacts")
    .text
    .lines()
    .filter_map(|line| line.strip_prefix("gear.modifiers."))
    .map(String::from)
    .collect();

  (modifiers, import.notes.iter().map(ToString::to_string).collect())
}

#[test]
fn reads_what_an_artefact_takes_off_hits_as_the_game_of_the_tree_writes_it() {
  let later: GameMtlMaterial = GameMtlMaterial::new(1, "default");
  let first: GameMtlMaterial = GameMtlMaterial {
    density_factor: None,
    shoot_factor_mp: None,
    ..later.clone()
  };
  let second: GameMtlMaterial = GameMtlMaterial {
    shoot_factor_mp: None,
    ..later.clone()
  };
  let library = |material: GameMtlMaterial| Some(GameMtlFile::new(vec![material], Vec::new()));
  let amounts: &str = "burn_immunity = 0.25\nshock_immunity = 0\n";

  for (name, library) in [
    ("later", library(later)),
    ("second", library(second)),
    ("unknown", None),
  ] {
    let is_known: bool = library.is_some();
    let (modifiers, notes) = import_absorption(name, amounts, library);

    assert_eq!(
      modifiers,
      ["1 = { attribute = protection_burn, magnitude = 0.25 }"],
      "{name}"
    );
    assert_eq!(notes.is_empty(), is_known, "{name}: {notes:?}");
  }

  // What the first game leaves of a hit of 1, one type hurting its wearer more.
  let (modifiers, notes) = import_absorption(
    "first",
    "burn_immunity = 0.75\nshock_immunity = 1\nwound_immunity = 1.5\n",
    library(first),
  );

  assert_eq!(
    modifiers,
    [
      "1 = { attribute = protection_burn, magnitude = 0.25 }",
      "2 = { attribute = protection_cut, magnitude = -0.5 }",
    ]
  );
  assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn notes_an_absorption_that_names_a_missing_section() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[af_fire]\nclass = ARTEFACT\nhit_absorbation_sect = af_absent\n\n[af_plain]\nclass = ARTEFACT\nhit_absorbation_sect =\n",
  )
  .expect("the config");
  let import: XrayDefinitionImport =
    XrayDefinitionImport::read(&system, &XrayConfigFiles::default(), None).expect("imported");

  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    ["[af_fire] hit_absorbation_sect: names [af_absent], which is missing, so the artefact takes nothing off hits"]
  );
}
