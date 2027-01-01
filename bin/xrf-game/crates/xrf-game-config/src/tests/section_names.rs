use crate::file::config_file::ConfigFile;
use crate::file::section_names::SectionNames;

#[test]
fn names_stand_for_the_sections_that_they_spell_with_underscores() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[ammo_5.45]\n[ammo_9.18]\n[ammo_9_18]\n[clmbl#12]\n[bread]\n",
  )
  .expect("parsed");
  let names: SectionNames = SectionNames::of_system(Some(&system));

  assert_eq!(SectionNames::get_name("ammo_5.45"), "ammo_5_45");
  assert_eq!(SectionNames::get_name("WPN_AK74_HUD"), "wpn_ak74_hud");
  assert_eq!(SectionNames::get_name("clmbl#12"), "clmbl_12");
  assert_eq!(names.get_section("ammo_5_45"), "ammo_5.45");
  assert_eq!(names.get_section("clmbl_12"), "clmbl#12");
  assert_eq!(
    names.get_section("ammo_9_18"),
    "ammo_9.18",
    "the one with a dot of the two"
  );
  assert_eq!(names.get_section("bread"), "bread");
  assert_eq!(SectionNames::of_system(None).get_section("ammo_5_45"), "ammo_5_45");
}
