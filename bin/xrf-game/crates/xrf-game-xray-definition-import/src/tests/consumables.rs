use xrf_game_config::ConfigFile;
use xrf_ltx::Ltx;

use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

fn import(system: &str) -> XrayDefinitionImport {
  XrayDefinitionImport::read(
    &ConfigFile::parse("system.ltx", system).expect("the config"),
    &XrayConfigFiles::default(),
    None,
  )
  .expect("imported")
}

fn text(import: &XrayDefinitionImport) -> String {
  let items: Vec<&DefinitionImportFile> = import
    .files
    .iter()
    .filter(|file| file.path.starts_with("items/"))
    .collect();

  assert_eq!(items.len(), 1);
  assert_eq!(items[0].path, "items/consumables.ltx");

  items[0].text.replace("\r\n", "\n")
}

#[test]
fn writes_a_usage_then_its_instant_effect_and_one_for_each_booster() {
  let import: XrayDefinitionImport = import(
    "\
[bread]
class = S_FOOD
boost_health_restore = 0.002
boost_max_weight = 0.0
boost_time = 5.0
eat_portions_num = 1
eat_satiety = 0.6
use_sound = interface\\inv_food

[drug_psy_blockade]
class = II_FOOD
boost_telepat_immunity = 0.05
boost_time = 60.0
eat_alcohol = -0.1
eat_health = 0.25
wounds_heal_perc = 1.5
",
  );

  assert_eq!(
    text(&import),
    "\
[item.bread]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.bread.usage]
sound = interface\\inv_food
effects = bread, bread_boost_health_restore

[effect.bread]
changes.1 = { attribute = satiety, amount = 0.6 }

[effect.bread_boost_health_restore]
duration = 5
modifiers.1 = { attribute = health_restore, magnitude = 0.002 }
stacking.group = boost_health_restore

[item.drug_psy_blockade]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.drug_psy_blockade.usage]
effects = drug_psy_blockade, drug_psy_blockade_boost_telepat_immunity

[effect.drug_psy_blockade]
changes.1 = { attribute = health, amount = 0.25 }
changes.2 = { attribute = wounds, amount = 1 }
changes.3 = { attribute = alcohol, amount = -0.1 }

[effect.drug_psy_blockade_boost_telepat_immunity]
duration = 60
modifiers.1 = { attribute = immunity_psychic, magnitude = -0.05 }
stacking.group = boost_telepat_immunity
"
  );
  assert_eq!(import.files[0].definitions, 6);
  assert!(import.notes.is_empty(), "{:?}", import.notes);
  assert!(Ltx::is_formatted(import.files[0].text.as_bytes()).expect("the text parses"));
}

#[test]
fn reads_uses_by_max_uses_then_portions_and_names_an_item_without_dots() {
  let import: XrayDefinitionImport = import(
    "\
[flask]
class = S_FOOD
eat_portions_num = 7
max_uses = 3
remove_after_use = false
use_sound = drink

[Tea_1.5]
class = S_FOOD
eat_portions_num = 2
use_sound = drink

[well]
class = S_FOOD
max_uses = 255
use_sound = drink
",
  );

  assert_eq!(
    text(&import),
    "\
[item.flask]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.flask.usage]
uses = 3
is_removed_when_spent = false
sound = drink

[item.tea_1_5]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.tea_1_5.usage]
uses = 2
sound = drink

[item.well]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.well.usage]
uses = unlimited
sound = drink
"
  );
}

#[test]
fn notes_what_it_leaves_out() {
  let import: XrayDefinitionImport = import(
    "\
[booster]
class = S_FOOD
boost_health_restore = 0.0
eat_health = 0

[empty]
class = S_FOOD
max_uses = 0
eat_health = 1

[medkit]
class = S_FOOD
apply_time_sec = 2
boost_health_restore = 0.01
eat_health = 0.5
eat_max_power = 0.1

[esc_lamp]
class = O_PHYS_S
eat_health = 1
",
  );

  assert_eq!(
    text(&import),
    "\
[item.booster]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.empty]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.medkit]
type = consumable
category = food
is_listed = false
weight = 0
cost = 0

[item.medkit.usage]
effects = medkit

[effect.medkit]
changes.1 = { attribute = health, amount = 0.5 }
"
  );
  assert_eq!(
    import.notes.iter().map(ToString::to_string).collect::<Vec<String>>(),
    [
      "[booster]: does nothing when used, so it is written as not for using",
      "[empty]: holds no use, so it is written as not for using",
      "[medkit] eat_max_power: the game has no maximum stamina to raise yet",
      "[medkit] apply_time_sec: the game makes a use's changes at once, not over time",
      "[medkit] boost_health_restore: has no `boost_time` to last, so it is left out",
      "[empty]: nothing is imported of eat_health",
    ]
  );
}

#[test]
fn gives_no_file_of_items_of_configs_with_no_item() {
  let import: XrayDefinitionImport = import("[esc_lamp]\nclass = O_PHYS_S\n");

  assert_eq!(
    import
      .files
      .iter()
      .map(|file| file.path.as_str())
      .collect::<Vec<&str>>(),
    ["entities/props.ltx", "game/damage_types.ltx", "game/body_zones.ltx"]
  );
  assert!(import.notes.is_empty());
}
