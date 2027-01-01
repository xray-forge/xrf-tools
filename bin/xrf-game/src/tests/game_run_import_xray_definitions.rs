//! Exit code of `import-xray-definitions`, and the models it writes.

use std::path::{Path, PathBuf};

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_error::XrfResult;
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_server::GameFileSystem;
use xrf_game_xray_definition_import::XrayDefinitionImport;
use xrf_model_xray_import::ModelImportReport;
use xrf_model_xray_import::fixtures::PartFixture;
use xrf_testing::GeneratedResources;

use crate::launch::game_import_xray_definitions_plan::GameImportXrayDefinitionsPlan;
use crate::launch::game_model_import_mode::GameModelImportMode;
use crate::launch::game_tree_options::GameTreeOptions;
use crate::run::game_exit::GameExit;
use crate::run::headless::game_model_import::GameModelImport;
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

/// Creates a tree of one item and one model, with a model that does not read, and returns its root.
fn create_tree(name: &str) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(name)?;
  let model: Vec<u8> = PartFixture::render_model(&[PartFixture::new("wpn\\gun", "models\\model")])?;

  for directory in ["configs", "meshes/weapons", "textures/wpn"] {
    xrf_fs::create_dir_all(root.join(directory))?;
  }

  xrf_fs::write(root.join("configs/system.ltx"), "[bread]\nclass = S_FOOD\n")?;
  xrf_fs::write(root.join("textures/wpn/gun.dds"), b"dds")?;
  xrf_fs::write(root.join("meshes/weapons/gun.ogf"), model)?;
  xrf_fs::write(root.join("meshes/weapons/broken.ogf"), b"no model")?;

  Ok(root)
}

#[test]
fn writes_models_beside_the_definitions_and_leaves_the_textures() -> XrfResult {
  let root: PathBuf = create_tree("game/import-models")?;
  let written: PathBuf = root.join("written");
  let import: GameModelImport = GameModelImport::new(&written.join("definitions"))?;
  let report: ModelImportReport = import.stage(&GameFileSystem::mount(&root)?, false)?.publish()?;
  let mut output: Vec<u8> = Vec::new();

  import.write_report(&report, &mut output)?;

  let output: String = String::from_utf8(output).expect("the report is text");

  assert!(
    output.starts_with("Note, not imported: meshes/weapons/broken.ogf: "),
    "{output}"
  );
  assert!(output.contains("Imported 1 of 2 model(s)"), "{output}");
  assert!(written.join("models/weapons/gun.glb").is_file());
  assert!(written.join("definitions/models/weapons/gun.ltx").is_file());
  assert!(!written.join("textures").exists());

  Ok(())
}

#[test]
fn writes_models_where_there_are_none_and_replaces_them_only_when_both_are_asked_for() -> XrfResult {
  let root: PathBuf = create_tree("game/import-models-again")?;
  let item: PathBuf = root.join("definitions/items/consumables.ltx");
  let model: PathBuf = root.join("models/weapons/gun.glb");
  let run = |is_forced: bool, models: GameModelImportMode| {
    GameRunImportXrayDefinitions::run(&GameImportXrayDefinitionsPlan {
      tree: GameTreeOptions {
        root: Some(root.clone()),
        is_caching: false,
      },
      directory: root.join("definitions"),
      spawn: None,
      is_forced,
      models,
    })
  };

  run(false, GameModelImportMode::Never)?;
  assert!(item.is_file());
  assert!(
    run(false, GameModelImportMode::Always).is_err(),
    "definitions are in the way"
  );
  assert!(!root.join("models").exists());

  run(true, GameModelImportMode::Auto)?;

  let imported: Vec<u8> = xrf_fs::read(&model)?;

  xrf_fs::write(&model, b"edited")?;
  run(true, GameModelImportMode::Auto)?;
  assert_eq!(xrf_fs::read(&model)?, b"edited");

  xrf_fs::remove_dir_all(root.join("definitions"))?;
  assert!(
    run(false, GameModelImportMode::Always).is_err(),
    "a model is in the way"
  );
  assert!(!item.exists());

  run(false, GameModelImportMode::Auto)?;
  assert!(item.is_file());
  assert_eq!(xrf_fs::read(&model)?, b"edited");

  run(true, GameModelImportMode::Always)?;
  assert_eq!(xrf_fs::read(&model)?, imported);

  xrf_fs::remove_dir_all(root.join("definitions"))?;
  xrf_fs::remove_dir_all(root.join("models"))?;
  run(false, GameModelImportMode::Auto)?;
  assert_eq!(xrf_fs::read(&model)?, imported);
  assert!(item.is_file());

  Ok(())
}

#[test]
fn writes_models_and_definitions_to_one_tree_by_a_path_that_goes_up() -> XrfResult {
  let root: PathBuf = create_tree("game/import-models-up")?;

  GameRunImportXrayDefinitions::run(&GameImportXrayDefinitionsPlan {
    tree: GameTreeOptions {
      root: Some(root.clone()),
      is_caching: false,
    },
    directory: root.join("written/definitions/models/.."),
    spawn: None,
    is_forced: false,
    models: GameModelImportMode::Always,
  })?;

  assert!(root.join("written/models/weapons/gun.glb").is_file());
  assert!(root.join("written/definitions/items/consumables.ltx").is_file());

  Ok(())
}

#[test]
fn says_why_it_writes_no_models_unless_told_not_to() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("game/import-no-models")?;
  let choose = |mode: GameModelImportMode, directory: &str| {
    let mut notes: Vec<String> = Vec::new();
    let import: Option<GameModelImport> = GameModelImport::choose(mode, &root.join(directory), &mut notes)?;

    XrfResult::Ok((import.is_some(), notes.join("\n")))
  };

  assert_eq!(choose(GameModelImportMode::Auto, "definitions")?, (true, String::new()));
  assert_eq!(
    choose(GameModelImportMode::Never, "definitions")?,
    (false, String::new())
  );
  assert!(choose(GameModelImportMode::Always, "out").is_err());

  let (is_importing, note): (bool, String) = choose(GameModelImportMode::Auto, "out")?;

  assert!(!is_importing && note.contains("'definitions'"), "{note}");

  xrf_fs::create_dir_all(root.join("models"))?;
  xrf_fs::write(root.join("models/gun.glb"), b"edited")?;

  let (is_importing, note): (bool, String) = choose(GameModelImportMode::Auto, "definitions")?;

  assert!(!is_importing && note.contains("'--force --models'"), "{note}");

  Ok(())
}

#[test]
fn takes_models_only_beside_a_directory_that_the_game_reads() {
  assert!(GameModelImport::new(Path::new("/gamedata/definitions")).is_ok());
  assert!(GameModelImport::new(Path::new("/definitions")).is_ok());

  let error: String = GameModelImport::new(Path::new("/out"))
    .err()
    .expect("the game reads no such directory")
    .to_string();

  assert!(
    error.contains("'--models'") && error.contains("'definitions'"),
    "{error}"
  );
}
