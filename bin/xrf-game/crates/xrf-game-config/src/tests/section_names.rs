use xrf_collections::BTreeMap;

use crate::file::config_file::ConfigFile;
use crate::file::section_names::SectionNames;

#[test]
fn names_stand_for_the_sections_whose_dots_they_write_as_underscores() {
  let system: ConfigFile =
    ConfigFile::parse("system.ltx", "[ammo_5.45]\n[ammo_9.18]\n[ammo_9_18]\n[bread]\n").expect("parsed");
  let names: SectionNames = SectionNames::of_system(Some(&system));
  let definitions: BTreeMap<String, u8> = BTreeMap::from([
    (String::from("ammo_5_45"), 1),
    (String::from("ammo_9_18"), 2),
    (String::from("bread"), 3),
    (String::from("new"), 4),
  ]);

  assert_eq!(SectionNames::get_name("ammo_5.45"), "ammo_5_45");
  assert_eq!(SectionNames::get_name("WPN_AK74_HUD"), "wpn_ak74_hud");
  assert_eq!(names.get_section("ammo_5_45"), "ammo_5.45");
  assert_eq!(names.get_section("bread"), "bread");
  assert_eq!(
    names
      .key_by_section(definitions.clone())
      .into_iter()
      .collect::<Vec<(String, u8)>>(),
    [
      (String::from("ammo_5.45"), 1),
      (String::from("ammo_9.18"), 2),
      (String::from("ammo_9_18"), 2),
      (String::from("bread"), 3),
      (String::from("new"), 4),
    ]
  );
  assert_eq!(
    SectionNames::of_system(None).key_by_section(definitions.clone()),
    definitions
  );
}
