//! Models read from the definition files of a tree.

use std::path::PathBuf;

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::model::{MaterialRemap, ModelDefinitions, ModelName, ModelSource};

const GUARD: &str = "[model.actors.guard]\nsource = meshes\\actors\\guard.glb\n\n\
                     [model.actors.medic]\nsource = \"meshes\\actors\\guard.glb\"\n\
                     material_remaps.1 = { from = guard\\models.model, to = medic\\models.model }\n";

fn layer(path: &str, text: &str) -> DefinitionLayer {
  DefinitionLayer {
    files: vec![DefinitionSource {
      path: path.to_owned(),
      bytes: text.as_bytes().to_vec(),
    }],
  }
}

#[test]
fn reads_the_files_of_its_directory_at_any_depth_and_no_others() {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let root: PathBuf = GeneratedTree::fill(
    "model_definitions/layer",
    &[
      ("definitions/models/actors/guard.LTX", GUARD),
      ("definitions/models/patch.ltx", "![model.actors.guard]\n"),
      ("definitions/models/actors/medic.user_data.ini", "[model.actors.user]\n"),
      ("definitions/guard.ltx", GUARD),
      // X-Ray keeps the partitions of a model beside it.
      ("meshes/actors/arm.ltx", "[part_0]\nbip01 =\npartition_name = default\n"),
    ],
  )
  .expect("the tree is written");
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root).expect("the tree mounts");

  let search: XraySearch = XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all());
  let paths: Vec<String> = ModelDefinitions::read_layer(&search, &mut issues)
    .expect("the files read")
    .files
    .into_iter()
    .map(|file| file.path)
    .collect();

  assert_eq!(
    paths,
    [
      "definitions\\models\\actors\\guard.ltx",
      "definitions\\models\\patch.ltx"
    ]
  );
  assert!(issues.is_empty(), "{issues:?}");
}

#[test]
fn reports_a_file_that_cannot_be_read_and_reads_the_others() {
  let root: PathBuf = GeneratedTree::fill(
    "model_definitions/lost",
    &[
      ("definitions/models/a.ltx", GUARD),
      ("definitions/models/b.ltx", "[model.b]\n"),
    ],
  )
  .expect("the tree is written");
  let mut vfs: XrayVfs = XrayVfs::new();
  let mut issues: DefinitionIssues = DefinitionIssues::default();

  vfs.mount_directory("", &root).expect("the tree mounts");
  // The mounted tree still lists it.
  xrf_fs::remove_file(root.join("definitions/models/b.ltx")).expect("the file is removed");

  let search: XraySearch = XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all());
  let layer: DefinitionLayer = ModelDefinitions::read_layer(&search, &mut issues).expect("the directory is searched");

  assert_eq!(layer.files.len(), 1);
  assert_eq!(issues.count_failures(), 1, "{issues:?}");
  assert_eq!(
    issues.iter().next().map(|it| &*it.location.file),
    Some("definitions\\models\\b.ltx")
  );
}

#[test]
fn tells_what_a_model_is_drawn_from_by_the_place_it_would_have() {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let mod_layer: DefinitionLayer = layer(
    "definitions\\models\\patch.ltx",
    "![model.actors.guard]\nsource = meshes\\actors\\captain.glb\n",
  );
  let definitions: ModelDefinitions = ModelDefinitions::read(
    &[layer("definitions\\models\\guard.ltx", GUARD), mod_layer],
    &mut issues,
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    definitions.get(&ModelName::of_place("Meshes/Actors/Medic")),
    Some(&ModelSource {
      path: String::from("meshes\\actors\\guard.glb"),
      material_remaps: vec![MaterialRemap {
        from: String::from("guard\\models.model"),
        to: String::from("medic\\models.model"),
      }],
      definition: "definitions\\models\\guard.ltx".into(),
    })
  );
  assert_eq!(
    definitions.get("actors.guard").map(|it| it.path.as_str()),
    Some("meshes\\actors\\captain.glb")
  );
  assert_eq!(definitions.get("actors.captain"), None);
}

#[test]
fn reports_a_model_without_a_source_and_keeps_the_others() {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let definitions: ModelDefinitions = ModelDefinitions::read(
    &[layer("a.ltx", &format!("[model.actors.nobody]\n\n{GUARD}"))],
    &mut issues,
  );

  assert_eq!(issues.count_failures(), 1, "{issues:?}");
  assert!(definitions.get("actors.nobody").is_none());
  assert!(definitions.get("actors.medic").is_some());
}
