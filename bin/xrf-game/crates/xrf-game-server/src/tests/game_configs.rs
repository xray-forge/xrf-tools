//! The tree's configs reading a text held outside them, as a visual's user data is: its includes are read from the
//! config directory, one the tree lacks adds nothing, and one that does not parse refuses the text.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;

/// What the text is called, a visual's name as its user data is read by.
const NAME: &str = "actors\\stalker\\stalker_1";

/// A text with a section of its own beside the include.
const TEXT: &str = "#include \"creatures\\immunities.ltx\"\n\n[own]\nvalue = own\n";

/// Reads [`TEXT`] through the configs of a tree generated as `name`, holding `files` beside its `system.ltx`.
fn read_text(name: &str, files: &[(&str, &str)]) -> XrfResult<ConfigFile> {
  let files: Vec<(&str, &str)> = [("configs/system.ltx", "")].iter().chain(files).copied().collect();
  let root: PathBuf = GeneratedTree::fill(&format!("game/configs-{name}"), &files).expect("the tree is written");

  GameFileSystem::mount(&root)
    .expect("the tree mounts")
    .open_configs()
    .expect("the configs open")
    .read_text(NAME, TEXT)
}

/// The value of `key` in `section` of `file`.
fn get<'a>(file: &'a ConfigFile, section: &str, key: &str) -> Option<&'a str> {
  file.get_ltx().section(section)?.get(key)
}

#[test]
fn reads_a_texts_include_from_the_config_directory() {
  let file: ConfigFile = read_text(
    "text-include",
    &[("configs/creatures/immunities.ltx", "[included]\nvalue = included\n")],
  )
  .expect("the text reads");

  assert_eq!(file.get_path(), NAME);
  assert_eq!(get(&file, "included", "value"), Some("included"));
  assert_eq!(get(&file, "own", "value"), Some("own"));
}

#[test]
fn reads_a_text_without_the_include_the_tree_lacks() {
  let file: ConfigFile = read_text("text-missing-include", &[]).expect("the text reads");

  assert_eq!(file.get_section_names().collect::<Vec<_>>(), ["own"]);
}

#[test]
fn refuses_a_text_whose_include_does_not_parse() {
  assert!(
    read_text(
      "text-broken-include",
      &[("configs/creatures/immunities.ltx", "[included\n")]
    )
    .is_err()
  );
}
