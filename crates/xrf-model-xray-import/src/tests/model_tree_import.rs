use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XraySearch, XraySearchPlan};

use crate::fixtures::{BankFixture, PartFixture};
use crate::tree::model_import_report::ModelImportReport;
use crate::tree::model_source_file::ModelSourceFile;
use crate::tree::model_tree_import::ModelTreeImport;
use crate::tree::staged_model_import::StagedModelImport;

/// Creates a tree of two models of one shape that play one bank, with a model that is not under `meshes`.
fn create_tree(name: &str) -> XrfResult<(PathBuf, XraySearch)> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("model-tree-import/{name}"))?;
  let tree: PathBuf = root.join("tree");
  let model: Vec<u8> = PartFixture::render_model_playing(&[PartFixture::new("wpn\\gun", "models\\model")], &["walk"])?;

  xrf_fs::create_dir_all(tree.join("meshes"))?;
  xrf_fs::create_dir_all(tree.join("textures/wpn"))?;
  xrf_fs::create_dir_all(tree.join("spare"))?;
  xrf_fs::write(tree.join("textures/wpn/gun.dds"), b"dds")?;
  xrf_fs::write(tree.join("meshes/walk.omf"), BankFixture::new(&["walk_0"]).render()?)?;

  for place in ["meshes/a.ogf", "meshes/b.ogf", "spare/c.ogf"] {
    xrf_fs::write(tree.join(place), &model)?;
  }

  let search: XraySearch = XraySearchPlan::new()
    .with_root_mode("tree", &tree, XrayMountMode::Directory)?
    .open()?;

  Ok((root.join("written"), search))
}

/// Stages an import that replaces what is at the destination.
fn stage(
  destination: &Path,
  search: &XraySearch,
  files: Vec<ModelSourceFile>,
  is_copying_textures: bool,
) -> XrfResult<StagedModelImport> {
  ModelTreeImport {
    destination,
    search: search.clone(),
    format: GltfFormat::Binary,
    is_forced: true,
    is_copying_textures,
  }
  .stage(files)
}

#[test]
fn tells_whether_a_tree_has_models_by_their_files_alone() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("model-tree-import/standing")?;

  assert!(!ModelTreeImport::has_models(&root.join("missing"))?);

  xrf_fs::create_dir_all(root.join("models/a"))?;
  xrf_fs::write(root.join("models/.notes"), b"")?;
  assert!(!ModelTreeImport::has_models(&root)?, "no model in it");

  for file in ["models/a/b.gltf", "definitions/models/a/b.ltx"] {
    let file: PathBuf = root.join(file);

    xrf_fs::create_dir_all(root.join("definitions/models/a"))?;
    xrf_fs::write(&file, b"")?;
    assert!(ModelTreeImport::has_models(&root)?, "{}", file.display());
    xrf_fs::remove_file(&file)?;
  }

  Ok(())
}

#[test]
fn imports_what_a_searched_tree_has_under_its_meshes() -> XrfResult {
  let (written, search) = create_tree("searched")?;
  let report: ModelImportReport = stage(&written, &search, ModelSourceFile::list_all(&search)?, false)?.publish()?;

  assert_eq!((report.imported, report.variants, report.imported_banks), (2, 1, 1));
  assert!(report.findings.is_empty() && report.missing_textures.is_empty());
  assert!(written.join("models/a.glb").is_file() && written.join("models/walk.glb").is_file());
  assert!(written.join("definitions/models/b.ltx").is_file());
  assert_eq!(report.textures, 1);
  assert!(!written.join("textures").exists());

  Ok(())
}

#[test]
fn shares_a_file_and_a_rig_by_place_whatever_the_order_of_the_files_is() -> XrfResult {
  let (written, search) = create_tree("order")?;
  let mut files: Vec<ModelSourceFile> = ModelSourceFile::list_all(&search)?;

  files.reverse();
  stage(&written, &search, files, true)?.publish()?;

  let second: String = xrf_fs::read_to_string(written.join("definitions/models/b.ltx"))?;

  assert!(
    second.contains("source = models\\a.glb") && second.contains("rig = a"),
    "{second}"
  );
  assert!(!written.join("models/b.glb").exists());
  assert_eq!(xrf_fs::read(written.join("textures/wpn/gun.dds"))?, b"dds");

  Ok(())
}

#[test]
fn refuses_two_models_of_one_place_naming_both() -> XrfResult {
  let (written, search) = create_tree("one-place")?;
  let files: Vec<ModelSourceFile> = ["meshes/Gun.ogf", "meshes/gun.ogf"]
    .map(|place| ModelSourceFile::Host {
      file: PathBuf::from(place),
      place: String::from(place),
    })
    .into();
  let error: String = stage(&written, &search, files, true)
    .err()
    .expect("expect the models to be refused")
    .to_string();

  assert!(error.contains("Gun.ogf") && error.contains("gun.ogf"), "{error}");
  assert!(!written.exists());

  Ok(())
}

#[test]
fn replaces_and_removes_files_only_once_it_is_published() -> XrfResult {
  let (written, search) = create_tree("published")?;
  let model: PathBuf = written.join("models/a.glb");
  let stale: PathBuf = written.join("models/a.gltf");
  let list = || ModelSourceFile::list_all(&search);

  stage(&written, &search, list()?, false)?.publish()?;

  let imported: Vec<u8> = xrf_fs::read(&model)?;

  xrf_fs::write(&model, b"edited")?;
  xrf_fs::write(&stale, b"the other form")?;

  let staged: StagedModelImport = stage(&written, &search, list()?, false)?;

  assert_eq!(xrf_fs::read(&model)?, b"edited");
  assert!(stale.exists());
  drop(staged);
  assert_eq!(xrf_fs::read(&model)?, b"edited");

  let report: ModelImportReport = stage(&written, &search, list()?, false)?.publish()?;

  assert_eq!(xrf_fs::read(&model)?, imported);
  assert_eq!(report.removed, ["models/a.gltf"]);
  assert!(!stale.exists());

  Ok(())
}

#[test]
fn leaves_an_empty_destination_without_files_when_it_is_dropped() -> XrfResult {
  let (written, search) = create_tree("dropped")?;

  drop(stage(&written, &search, ModelSourceFile::list_all(&search)?, true)?);

  for directory in ["models", "definitions/models", "textures/wpn"] {
    let directory: PathBuf = written.join(directory);

    assert!(
      !directory.exists() || xrf_fs::read_dir(&directory)?.next().is_none(),
      "{directory:?}"
    );
  }

  Ok(())
}
