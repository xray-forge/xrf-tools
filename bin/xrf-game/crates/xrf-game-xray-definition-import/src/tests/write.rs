use std::path::PathBuf;

use xrf_game_config::ConfigFile;
use xrf_testing::GeneratedTree;

use crate::import::definition_import_directory::DefinitionImportDirectory;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;

#[test]
fn replaces_a_file_already_there_only_when_forced() {
  let root: PathBuf = GeneratedTree::fill(
    "definition-import/written",
    &[("items/consumables.ltx", "[item.bread]\n"), ("notes.txt", "kept")],
  )
  .expect("the tree is written");
  let system: ConfigFile =
    ConfigFile::parse("system.ltx", "[bread]\nclass = S_FOOD\nuse_sound = eat\n").expect("the config");
  let import: XrayDefinitionImport =
    XrayDefinitionImport::read(&system, &XrayConfigFiles::default(), None).expect("imported");
  let read = || xrf_fs::read_to_string(root.join("items/consumables.ltx")).expect("the file");

  assert!(DefinitionImportDirectory::new(&root).check(&import, false).is_err());
  assert!(DefinitionImportDirectory::new(&root).check(&import, true).is_ok());
  assert!(DefinitionImportDirectory::new(&root).write(&import, false).is_err());
  assert_eq!(read(), "[item.bread]\n", "an edited file stays as it is");

  DefinitionImportDirectory::new(&root)
    .write(&import, true)
    .expect("replaced");

  assert_eq!(read(), import.files[0].text);
  assert_eq!(xrf_fs::read_to_string(root.join("notes.txt")).expect("kept"), "kept");
}

#[test]
fn a_file_that_cannot_be_written_leaves_the_others_as_they_were() {
  // A file stands where the directory of the entities would be.
  let root: PathBuf = GeneratedTree::fill(
    "definition-import/unwritable",
    &[("items/consumables.ltx", "[item.bread]\n"), ("entities", "a file")],
  )
  .expect("the tree is written");
  let system: ConfigFile = ConfigFile::parse("system.ltx", "[bread]\nclass = S_FOOD\n").expect("the config");
  let import: XrayDefinitionImport =
    XrayDefinitionImport::read(&system, &XrayConfigFiles::default(), None).expect("imported");

  assert!(import.files.iter().any(|file| file.path.starts_with("entities/")));
  assert!(DefinitionImportDirectory::new(&root).write(&import, true).is_err());
  assert_eq!(
    xrf_fs::read_to_string(root.join("items/consumables.ltx")).expect("the file"),
    "[item.bread]\n"
  );
}

#[test]
fn refuses_values_the_game_does_not_take_and_tells_each_of_every_file() {
  let system: ConfigFile = ConfigFile::parse("system.ltx", 
    "[vest]\nclass = E_STLK\ninv_weight = -1\nhit_fraction_actor = 2\nfire_wound_param_1 = 0.4\nfire_wound_param_2 = 0\n",
  )
  .expect("the config");
  let error: String = XrayDefinitionImport::read(&system, &XrayConfigFiles::default(), None)
    .expect_err("refused")
    .to_string();

  for expected in [
    "items/outfits.ltx: [item.vest] weight: is -1, and takes a number from 0",
    "equipment/armor.ltx: [armor.vest] bullets.hit_fraction: is 2, and takes a number from 0 to 1",
    "[armor.vest] bullets.piercing_bands.margin: is 0, and takes a number above 0",
  ] {
    assert!(error.contains(expected), "{expected}: {error}");
  }
}

#[test]
fn keeps_the_quotes_of_a_text_that_would_read_as_a_comment() {
  let system: ConfigFile =
    ConfigFile::parse("system.ltx", "[bread]\nclass = S_FOOD\ndescription = \"one; two\"\n").expect("the config");
  let import: XrayDefinitionImport =
    XrayDefinitionImport::read(&system, &XrayConfigFiles::default(), None).expect("the import");

  assert!(
    import.files[0].text.contains("description = \"one; two\""),
    "{}",
    import.files[0].text
  );
}
