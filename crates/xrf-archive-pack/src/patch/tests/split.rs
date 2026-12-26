//! Tests of comparing an installation's volumes with its own loose tree.

use std::path::PathBuf;

use crate::patch::tests::fixtures::{
  BASE_FILES, BINARY, CONFIG, CONFIG_EDITED, compare_split, create_installation, create_tree, destination, names_of,
  patch_split, published_bytes, published_names, split_config,
};
use crate::patch::{ArchivePatchResult, ArchivePatcher};

#[test]
fn an_installation_compares_its_volumes_against_its_own_loose_tree() {
  // No pair of paths gives this comparison: the loose tree wins on both sides of a merged installation, and `db\`
  // reaches only the volumes directly in it.
  let scope: &str = "patch_split_volumes_against_loose";
  let install: PathBuf = create_installation(
    scope,
    "game",
    BASE_FILES,
    &[
      ("configs\\system.ltx", CONFIG_EDITED),
      ("configs\\weapons\\abakan.ltx", CONFIG),
    ],
  );
  let result: ArchivePatchResult = compare_split(&install, &destination(scope));

  assert_eq!(
    names_of(&result.modified),
    ["configs\\system.ltx"],
    "the loose file that differs from its archived counterpart"
  );
  assert_eq!(
    names_of(&result.added),
    ["configs\\weapons\\abakan.ltx"],
    "the loose file no volume holds"
  );
  assert_eq!(
    result.unchanged, 0,
    "the rest of the release is untouched rather than compared, so it is not counted either"
  );
}

#[test]
fn a_loose_file_matching_its_archived_counterpart_is_not_carried() {
  // A modder copies a directory and edits one file, so the patch must carry only that file.
  let scope: &str = "patch_split_prunes_unchanged_copies";
  let install: PathBuf = create_installation(
    scope,
    "game",
    BASE_FILES,
    &[
      ("configs\\system.ltx", CONFIG_EDITED),
      // Copied out of the archive and never edited.
      ("configs\\weapons\\ak74.ltx", CONFIG),
      ("textures\\wall.dds", BINARY),
    ],
  );
  let into: PathBuf = destination(scope);
  let result: ArchivePatchResult = patch_split(&install, &into);

  assert_eq!(result.unchanged, 2, "the two untouched copies decided themselves out");
  assert_eq!(published_names(&into), ["configs\\system.ltx"]);
  assert_eq!(published_bytes(&into, "configs\\system.ltx"), CONFIG_EDITED);
}

#[test]
fn an_installation_with_nothing_loose_says_so_rather_than_blaming_the_path() {
  let scope: &str = "patch_split_nothing_loose";
  let install: PathBuf = create_installation(scope, "game", BASE_FILES, &[]);
  let message: String = ArchivePatcher::compare(&split_config(&install, &destination(scope)))
    .expect_err("an installation with an empty loose tree is refused")
    .to_string();

  assert!(
    message.contains("holds no file to compare"),
    "'{message}' says the loose tree is empty"
  );
  assert!(
    message.contains("gamedata"),
    "'{message}' says where the changed files go"
  );
}

#[test]
fn a_destination_inside_the_game_is_named_as_the_game() {
  // Patches are deployed to `db\patches\`, so it is a likely output directory.
  let scope: &str = "patch_split_destination_inside_the_game";
  let install: PathBuf = create_installation(scope, "game", BASE_FILES, &[("configs\\system.ltx", CONFIG_EDITED)]);
  let message: String = ArchivePatcher::patch(&split_config(&install, &install.join("db").join("patches")))
    .expect_err("a patch cannot be written into the tree it compares")
    .to_string();

  assert!(
    message.contains("is inside the game"),
    "'{message}' names the game rather than a role"
  );
}

#[test]
fn a_gamedata_tree_named_as_the_input_says_it_is_not_a_game() {
  // The mod directory was named instead of the game.
  let scope: &str = "patch_split_input_without_volumes";
  let loose: PathBuf = create_tree(scope, "mod", BASE_FILES);
  let message: String = ArchivePatcher::compare(&split_config(&loose, &destination(scope)))
    .expect_err("a tree with no volumes cannot supply both sides")
    .to_string();

  assert!(
    message.contains("holds no archive volumes"),
    "'{message}' says what the input is missing"
  );
}
