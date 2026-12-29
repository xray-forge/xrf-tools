use xrf_dialog::DialogPartners;
use xrf_game_config::ConfigFile;

use crate::import::xray_definition_import::XrayDefinitionImport;

const SYSTEM: &str = "\
[bread]
class = S_FOOD

[quest_pda]
class = S_PDA
custom_data = misc\\pda.ltx
story_id = quest_pda

[noah]
class = AI_STL_S
story_id = zat_noah

[crow]
class = AI_CROW

[noah_squad]
class = ON_OFF_S

[physic_door]
class = O_DSTR_S

[breakable_object]
class = O_BRKBL

[space_restrictor]
class = SPC_RS_S
custom_data =

[smart_terrain]
class = SMRTTRRN

[script_object]
class = SCRPTOBJ

[wpn_fake_missile]
class = G_FAKE

[spawn_group]
class = AI_SPGRP
";

/// Imports [`SYSTEM`] and returns the text of the file at `path`; empty when it is not written.
fn import(path: &str) -> String {
  let config: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("the config reads");

  XrayDefinitionImport::read(&config, &DialogPartners::default())
    .expect("the import reads")
    .files
    .into_iter()
    .find(|file| file.path == path)
    .map_or_else(String::new, |file| file.text.replace("\r\n", "\n"))
}

#[test]
fn writes_an_item_or_a_creature_only_for_what_its_own_definition_does_not_say() {
  assert_eq!(
    import("entities/items.ltx"),
    "[entity.quest_pda]\ncustom_data = misc\\pda.ltx\nstory_id = quest_pda\n"
  );
  assert_eq!(
    import("entities/creatures.ltx"),
    "[entity.noah]\nalife.schedule = creature\nstory_id = zat_noah\n"
  );
}

#[test]
fn writes_a_squad_a_prop_and_a_place_by_their_class() {
  assert_eq!(
    import("entities/squads.ltx"),
    "[entity.noah_squad]\nalife.switching = group\nalife.schedule = group\n"
  );
  assert_eq!(
    import("entities/props.ltx"),
    "[entity.physic_door]\nis_solid = true\n\n\
     [entity.breakable_object]\nis_solid = true\nalife.switching = always_online\n"
  );
}

#[test]
fn writes_every_place_even_one_with_nothing_to_say_and_leaves_out_what_makes_no_object() {
  assert_eq!(
    import("entities/zones.ltx"),
    "[entity.space_restrictor]\nalife.switching = always_online\n\n\
     [entity.smart_terrain]\nis_smart_terrain = true\nalife.switching = always_online\nalife.schedule = smart_terrain\n\n\
     [entity.script_object]\n"
  );
}
