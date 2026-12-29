use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_state::fixtures::definition_fixtures::read_definitions;

use crate::check::xray_section_check::XraySectionCheck;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

/// Returns the warnings of `system` for a tree with `definitions`.
fn check(system: &ConfigFile, definitions: &str) -> Vec<String> {
  let mut issues: ConfigIssues = ConfigIssues::default();

  XraySectionCheck::run(system, &read_definitions(definitions).entities, &mut issues);

  issues.iter().map(ToString::to_string).collect()
}

#[test]
fn warns_of_the_sections_that_lack_an_entity_and_of_the_entities_that_lack_their_item_or_creature() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[bread]\nclass = S_FOOD\n[noah]\nclass = AI_STL_S\n[door]\nclass = O_DSTR_S\n[tables]\nsize = 1\n",
  )
  .expect("the configs");
  let list = |definitions: &str| check(&system, definitions);

  assert_eq!(
    list("[entity.door]\n"),
    [
      "system.ltx [bread]: has no entity definition, as 2 of the 3 entity sections have none, so their \
       objects do nothing"
    ]
  );
  assert_eq!(
    list("[entity.door]\n[entity.bread]\n[entity.noah]\n"),
    [
      "system.ltx [bread]: has no item definition, as 1 of the 1 item sections have none, so nobody takes \
       or uses them",
      "system.ltx [noah]: has no creature definition, as 1 of the 1 creature sections have none, so they \
       neither move, attack nor take harm",
    ]
  );
  assert!(
    list(
      "[entity.door]\n[entity.bread]\nitem = food\n[item.food]\ntype = consumable\nweight = 1\ncost = 1\n\
       [entity.noah]\ncreature = man\n[creature.man]\ntype = stalker\n"
    )
    .is_empty()
  );
}

#[test]
fn warns_only_of_a_trader_once_the_configs_are_imported() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[old.bread]\nclass = S_FOOD\n[crow]\nclass = AI_CROW\n[door]\nclass = O_DSTR_S\n[yard]\nclass = SPC_RS_S\n\
     [owl]\nclass = AI_TRD_S\n[tables]\nclass =\n[rocket]\nclass = NOTHING\n",
  )
  .expect("the configs");
  let imported: String = XrayDefinitionImport::read(&system, &XrayConfigFiles::default(), None)
    .expect("the import reads")
    .files
    .into_iter()
    .map(|file| file.text)
    .collect();

  assert_eq!(
    check(&system, &imported),
    [
      "system.ltx [owl]: has no entity definition, as 1 of the 5 entity sections have none, so their objects do nothing"
    ]
  );
  assert_eq!(
    check(&system, &format!("{imported}[entity.owl]\n")),
    [
      "system.ltx [owl]: has no creature definition, as 1 of the 2 creature sections have none, so they neither move, \
       attack nor take harm"
    ]
  );
}
