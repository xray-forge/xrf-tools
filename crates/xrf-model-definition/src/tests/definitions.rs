//! Models read from the definition files of a tree.

use std::path::PathBuf;

use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::model::{MaterialRemap, ModelDefinitions, ModelName, ModelSource};
use crate::rig::{RigBone, RigDefinition, RigMask};

const GUARD: &str = "[model.actors.guard]\nsource = models\\actors\\guard.glb\n\n\
                     [model.actors.medic]\nsource = \"models\\actors\\guard.glb\"\n\
                     material_remaps.1 = { from = guard\\models.model, to = medic\\models.model }\n\
                     rig = actor\nclip_sets = [actor, \"medic.heal\"]\n\n\
                     [rig.actor.masks]\nlegs = [hip, knee]\narms = [hand]\n\n\
                     [rig.actor.bones]\nhip.mass = 4\nhip.joint.kind = rigid\n";

/// Clip sets of a file each, but for the name.
fn write_sets(names: &[&str]) -> String {
  names
    .iter()
    .map(|name| format!("[clip_set.{name}]\nsource = models\\{name}.glb\nblend_in = 0.1\nblend_out = 0.2\n\n"))
    .collect()
}

fn list_sets<'a>(definitions: &'a ModelDefinitions, groups: &[&str]) -> Vec<&'a str> {
  let groups: Vec<String> = groups.iter().map(|it| String::from(*it)).collect();

  definitions
    .list_clip_sets(&groups)
    .into_iter()
    .map(|it| it.name.as_str())
    .collect()
}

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
    "![model.actors.guard]\nsource = models\\actors\\captain.glb\n",
  );
  let definitions: ModelDefinitions = ModelDefinitions::read(
    &[
      layer("definitions\\models\\guard.ltx", GUARD),
      layer(
        "definitions\\models\\sets.ltx",
        &write_sets(&["actor.walk", "medic.heal"]),
      ),
      mod_layer,
    ],
    &mut issues,
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    definitions.get(&ModelName::of_place("Models/Actors/Medic")),
    Some(&ModelSource {
      path: String::from("models\\actors\\guard.glb"),
      material_remaps: vec![MaterialRemap {
        from: String::from("guard\\models.model"),
        to: String::from("medic\\models.model"),
      }],
      rig: Some(String::from("actor")),
      clip_sets: vec![String::from("actor"), String::from("medic.heal")],
      definition: "definitions\\models\\guard.ltx".into(),
    })
  );
  assert_eq!(
    definitions.get("actors.guard").map(|it| it.path.as_str()),
    Some("models\\actors\\captain.glb")
  );
  assert_eq!(definitions.get("actors.captain"), None);

  let rig: &RigDefinition = definitions.get_rig("actor").expect("the rig is declared");

  assert_eq!(
    rig.masks,
    [
      RigMask {
        name: String::from("arms"),
        bones: vec![String::from("hand")],
      },
      RigMask {
        name: String::from("legs"),
        bones: vec![String::from("hip"), String::from("knee")],
      },
    ]
  );
  assert_eq!(
    rig.bones,
    [RigBone {
      name: String::from("hip"),
      mass: 4.0,
      ..RigBone::default()
    }]
  );
  assert_eq!(definitions.get_rig("nobody"), None);
}

#[test]
fn a_name_stands_for_a_clip_set_and_those_below_it() {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let sets: String = write_sets(&["human", "human.walk", "human.rifle.aim", "human-old", "humanoid", "dog"]);
  let definitions: ModelDefinitions = ModelDefinitions::read(&[layer("sets.ltx", &sets)], &mut issues);

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    list_sets(&definitions, &["human"]),
    ["human", "human.rifle.aim", "human.walk"]
  );
  assert_eq!(
    list_sets(&definitions, &["dog", "human.walk", "human", "dog"]),
    ["dog", "human.walk", "human", "human.rifle.aim"],
    "each once, where it comes first"
  );
  assert!(list_sets(&definitions, &["hum", "human.wal", ""]).is_empty());
}

#[test]
fn warns_of_a_model_that_plays_what_no_set_is_named() {
  let read = |files: Vec<DefinitionSource>| -> Vec<String> {
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    ModelDefinitions::read(&[DefinitionLayer { files }], &mut issues);

    issues.iter().map(ToString::to_string).collect()
  };
  let file = |path: &str, text: &str| layer(path, text).files.remove(0);
  let guard = || {
    file(
      "guard.ltx",
      "[model.guard]\nsource = guard.glb\nclip_sets = [human, robot]\n",
    )
  };
  let sets = || file("sets.ltx", &write_sets(&["human.walk"]));

  assert_eq!(
    read(vec![guard(), sets()]),
    ["guard.ltx:3: warning: [model.guard] clip_sets: no clip set is named 'robot', nor starts with it"]
  );
  // The set may be in the file that does not read.
  assert_eq!(
    read(vec![guard(), sets(), file("lost.ltx", "[clip_set.robot\n")]).len(),
    1
  );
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
