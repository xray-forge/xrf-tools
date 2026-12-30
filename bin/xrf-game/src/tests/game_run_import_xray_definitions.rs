//! Exit code of `import-xray-definitions`.

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_xray_definition_import::XrayDefinitionImport;

use crate::run::game_exit::GameExit;
use crate::run::headless::game_run_import_xray_definitions::GameRunImportXrayDefinitions;

/// Returns the exit of an import whose files have the issues of a file holding `text`.
fn judge(text: &str) -> GameExit {
  let issues: DefinitionIssues = DefinitionLoader::new(
    DefinitionKinds::default(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("weapons.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  )
  .finish();

  GameRunImportXrayDefinitions::judge(&XrayDefinitionImport {
    issues,
    ..XrayDefinitionImport::default()
  })
}

#[test]
fn exits_as_invalid_only_when_the_game_would_refuse_the_files() {
  assert_eq!(judge("[weapon.unread]\nrate = 1\n").code, GameExit::SUCCESS_CODE);
  assert_eq!(judge("rate = 1\n").code, GameExit::INVALID_CONFIGS_CODE);
}

#[test]
fn places_from_the_only_spawn_of_a_tree_and_asks_which_of_several() {
  let find =
    |spawns: &[&str]| GameRunImportXrayDefinitions::find_spawn(spawns.iter().copied().map(String::from).collect());

  assert_eq!(find(&[]).expect("no spawn is no error"), None);
  assert_eq!(find(&["all"]).expect("the only one"), Some(String::from("all")));

  let error: String = find(&["all", "test"]).expect_err("which one is not said").to_string();

  assert!(error.contains("'--spawn'") && error.contains("all, test"), "{error}");
}
