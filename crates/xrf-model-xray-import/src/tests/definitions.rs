use std::path::PathBuf;

use xrf_definition::{
  DefinitionIssues, DefinitionKindParts, DefinitionLayer, DefinitionSource, DefinitionTree, DefinitionTreeChecker,
};
use xrf_error::XrfResult;
use xrf_gltf::GltfFormat;
use xrf_ltx_schema::LtxSchemaSet;
use xrf_model_definition::ModelSchemas;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XraySearch, XraySearchPlan};

use crate::fixtures::{BankFixture, PartFixture};
use crate::{ImportedClips, ImportedModel, SharedRigs, SharedSources, XrayModelImport, XrayMotionImport};

fn parts() -> [PartFixture; 1] {
  [PartFixture::new("wpn\\gun", "models\\model")]
}

/// Opens a tree with the bank `meshes\walk_animation.omf` and a model that plays it.
fn open(tree: &str) -> XrfResult<XraySearch> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("definitions/{tree}"))?;

  xrf_fs::create_dir_all(root.join("meshes"))?;
  xrf_fs::write(
    root.join("meshes/walk_animation.omf"),
    BankFixture::new(&["walk fwd", "$editor"]).render()?,
  )?;
  xrf_fs::write(root.join("meshes/walker.ogf"), render_playing(&["walk_animation"])?)?;

  XraySearchPlan::new()
    .with_root_mode("tree", &root, XrayMountMode::Directory)?
    .open()
}

fn render_playing(references: &[&str]) -> XrfResult<Vec<u8>> {
  PartFixture::render_model_playing(&parts(), references)
}

fn import(search: &XraySearch, ogf: Vec<u8>, name: &str) -> XrfResult<ImportedModel> {
  XrayModelImport::new(search, GltfFormat::Binary).import(ogf, &XrayLogicalPath::new(&format!("meshes\\{name}.ogf"))?)
}

/// Lists what the schemas say against `files`.
fn check(files: &[&str]) -> Vec<String> {
  let schemas: LtxSchemaSet = ModelSchemas::create();
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layer: DefinitionLayer = DefinitionLayer {
    files: files
      .iter()
      .enumerate()
      .map(|(index, it)| DefinitionSource {
        path: format!("{index}.ltx"),
        bytes: it.as_bytes().to_vec(),
      })
      .collect(),
  };
  let mut tree: DefinitionTree = DefinitionTree::read(&[layer], &DefinitionKindParts::from(&schemas), &mut issues);

  DefinitionTreeChecker::check(&mut tree, &schemas, &mut issues);

  issues.iter().map(ToString::to_string).collect()
}

#[test]
fn writes_definitions_that_the_schemas_accept_together() -> XrfResult {
  let search: XraySearch = open("accepted")?;
  let model: ImportedModel = import(&search, render_playing(&["Walk_Animation"])?, "walker")?;
  let door: ImportedModel = import(
    &search,
    PartFixture::render_model_holding(&parts(), &BankFixture::new(&["open"]).create())?,
    "door",
  )?;
  let bank: Vec<u8> = BankFixture::new(&["walk fwd", "$editor"]).render()?;
  let clips: Vec<ImportedClips> = XrayMotionImport::new(&search, GltfFormat::Binary)
    .import(bank, &XrayLogicalPath::new("meshes\\walk_animation.omf")?)?;
  let rigs: [String; 2] = [&model, &door].map(|it| it.format_rig().expect("the model has bones"));
  let model: String = model.format_definitions("walker");
  let door: String = door.format_definitions("door");
  let clips: String = clips[0].format_definitions();

  assert_eq!(
    check(&[&model, &door, &clips, &rigs[0], &rigs[1]]),
    Vec::<String>::new()
  );
  assert!(
    model.starts_with("[model.walker]\nsource = models\\walker.glb\nrig = walker\nclip_sets = [walk_animation]\n"),
    "{model}"
  );
  assert!(
    rigs[0].starts_with("[rig.walker.masks]\nlegs = [bip01_bone_00, bip01_bone_02]\ntorso = [bip01_bone_01]\n"),
    "{}",
    rigs[0]
  );
  assert!(
    door.contains("clip_sets = [door]\n") && door.contains("\n[clip_set.door]\n"),
    "{door}"
  );
  assert!(
    clips.starts_with("[clip_set.walk_animation]\nsource = models\\walk_animation.glb\nprefix = walk_\nrate = 30\n"),
    "{clips}"
  );

  Ok(())
}

#[test]
fn names_the_last_bank_first_and_reports_one_that_is_not_there() -> XrfResult {
  let search: XraySearch = open("references")?;
  let model: ImportedModel = import(
    &search,
    render_playing(&["hands\\*.omf", "Lost_Animation", "walk_animation"])?,
    "walker",
  )?;

  assert_eq!(
    model.definition.clip_sets,
    ["walk_animation", "lost_animation", "hands"]
  );
  assert_eq!(model.missing_banks, ["hands\\*.omf", "lost_animation"]);

  Ok(())
}

#[test]
fn tells_why_a_bank_or_a_list_of_partitions_that_is_there_does_not_read() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("definitions/unread")?;

  xrf_fs::create_dir_all(root.join("meshes"))?;
  xrf_fs::write(root.join("meshes/walk.omf"), BankFixture::new(&["walk"]).render()?)?;
  xrf_fs::write(root.join("meshes/broken.omf"), b"broken")?;
  xrf_fs::write(root.join("meshes/walker.ltx"), "[part_0\n")?;

  let search: XraySearch = XraySearchPlan::new()
    .with_root_mode("tree", &root, XrayMountMode::Directory)?
    .open()?;
  let model: ImportedModel = import(&search, render_playing(&["walk", "broken"])?, "walker")?;
  let unread: Vec<&str> = model.unread_files.keys().map(XrayLogicalPath::as_str).collect();

  assert_eq!(model.definition.clip_sets, ["broken", "walk"]);
  assert!(model.missing_banks.is_empty());
  assert_eq!(unread, ["meshes\\broken.omf", "meshes\\walker.ltx"]);
  assert!(model.unread_files.values().all(|it| !it.is_empty()));
  assert_eq!(model.rig.masks.len(), 2);

  Ok(())
}

#[test]
fn names_each_bank_of_a_directory_the_last_first() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("definitions/directory")?;

  xrf_fs::create_dir_all(root.join("meshes/hands"))?;

  for bank in ["base", "hands/a", "hands/b"] {
    xrf_fs::write(
      root.join(format!("meshes/{bank}.omf")),
      BankFixture::new(&["idle"]).render()?,
    )?;
  }

  let search: XraySearch = XraySearchPlan::new()
    .with_root_mode("tree", &root, XrayMountMode::Directory)?
    .open()?;
  let model: ImportedModel = import(&search, render_playing(&["base", "hands\\*.omf"])?, "walker")?;

  assert_eq!(model.definition.clip_sets, ["hands.b", "hands.a", "base"]);
  assert!(model.missing_banks.is_empty());

  Ok(())
}

#[test]
fn shares_a_rig_only_between_models_that_play_a_bank_together() -> XrfResult {
  let search: XraySearch = open("shared")?;
  let mut rigs: SharedRigs = SharedRigs::default();
  let mut name = |ogf: Vec<u8>, name: &str| import(&search, ogf, name).map(|it| rigs.name_rig(&it));

  assert_eq!(name(render_playing(&["walk_animation"])?, "first")?, "first");
  assert_eq!(name(render_playing(&["walk_animation", "run"])?, "second")?, "first");
  assert_eq!(name(PartFixture::render_model(&parts())?, "third")?, "third");
  assert_eq!(name(PartFixture::render_model(&parts())?, "fourth")?, "fourth");

  Ok(())
}

#[test]
fn keeps_the_rig_that_an_earlier_import_wrote() -> XrfResult {
  let search: XraySearch = open("kept")?;
  let mut rigs: SharedRigs = SharedRigs::keeping([String::from("second")].into_iter().collect());
  let mut name = |name: &str| import(&search, render_playing(&["walk_animation"])?, name).map(|it| rigs.name_rig(&it));

  assert_eq!(name("first")?, "first");
  assert_eq!(name("second")?, "second");
  assert_eq!(name("third")?, "first");

  Ok(())
}

#[test]
fn takes_the_bones_of_a_mask_from_the_partition_file_of_the_model() -> XrfResult {
  let search: XraySearch = open("partitions")?;
  let root: PathBuf = GeneratedResources::create_dir("definitions/partitions-own")?;

  xrf_fs::create_dir_all(root.join("meshes"))?;
  xrf_fs::write(
    root.join("meshes/walker.ltx"),
    b"[part_0]\nbip01_bone_00 =\npartition_name = feet\n[part_1]\nbip01_bone_01 =\nBip01_Bone_02 =\n",
  )?;
  xrf_fs::write(
    root.join("meshes/walk_animation.omf"),
    BankFixture::new(&["walk"]).render()?,
  )?;

  let own: XraySearch = XraySearchPlan::new()
    .with_root_mode("tree", &root, XrayMountMode::Directory)?
    .open()?;
  let read = |search: &XraySearch| -> XrfResult<Vec<Vec<String>>> {
    Ok(
      import(search, render_playing(&["walk_animation"])?, "walker")?
        .rig
        .masks
        .into_iter()
        .map(|it| std::iter::once(it.name).chain(it.bones).collect())
        .collect(),
    )
  };

  assert_eq!(
    read(&search)?,
    [
      vec!["legs", "bip01_bone_00", "bip01_bone_02"],
      vec!["torso", "bip01_bone_01"]
    ]
  );
  assert_eq!(
    read(&own)?,
    [
      vec!["legs", "bip01_bone_00"],
      vec!["torso", "bip01_bone_01", "bip01_bone_02"]
    ]
  );

  Ok(())
}

#[test]
fn takes_the_clips_of_a_shared_file_from_it_too() -> XrfResult {
  let search: XraySearch = open("variant-clips")?;
  let ogf: Vec<u8> = PartFixture::render_model_holding(&parts(), &BankFixture::new(&["open"]).create())?;
  let mut sources: SharedSources = SharedSources::default();
  let mut first: ImportedModel = import(&search, ogf.clone(), "a\\door")?;
  // Clips are named after the file, so only one of the same name has them.
  let mut second: ImportedModel = import(&search, ogf, "b\\door")?;

  assert!(!sources.share(&mut first));
  assert!(sources.share(&mut second));

  let rig: String = first.format_rig().expect("the model has bones");
  let text: String = second.format_definitions(&first.name);

  assert_eq!(text.matches("source = models\\a\\door.glb\n").count(), 2, "{text}");
  assert_eq!(
    check(&[&first.format_definitions(&first.name), &rig, &text]),
    Vec::<String>::new()
  );

  Ok(())
}

#[test]
fn shares_the_file_of_a_model_with_those_that_differ_in_materials_alone() -> XrfResult {
  let search: XraySearch = open("variants")?;
  let render =
    |textures: [&'static str; 2]| PartFixture::render_model(&textures.map(|it| PartFixture::new(it, "models\\model")));
  let other_shape: [PartFixture; 2] = ["a", "b"].map(|it| PartFixture {
    last_uv: [0.0, 0.5],
    ..PartFixture::new(it, "models\\model")
  });
  let mut sources: SharedSources = SharedSources::keeping([String::from("kept")].into_iter().collect());
  let mut share = |ogf: Vec<u8>, name: &str| -> XrfResult<Option<String>> {
    let mut model: ImportedModel = import(&search, ogf, name)?;

    Ok(sources.share(&mut model).then(|| {
      model
        .format_definitions(name)
        .lines()
        .skip(1)
        .take(3)
        .collect::<Vec<&str>>()
        .join("|")
    }))
  };

  assert_eq!(share(render(["a", "a"])?, "one")?, None);
  // One material cannot become two, so this is the file of those after it.
  assert_eq!(share(render(["a", "b"])?, "two")?, None);
  assert_eq!(share(PartFixture::render_model(&other_shape)?, "shape")?, None);
  assert_eq!(share(render(["a", "b"])?, "kept")?, None);
  assert_eq!(
    share(render(["a", "a"])?, "twin")?.as_deref(),
    Some("source = models\\one.glb|rig = twin")
  );
  assert_eq!(
    share(render(["b", "a"])?, "swap")?.as_deref(),
    Some(
      "source = models\\two.glb|material_remaps.1 = { from = a\\models.model, to = b\\models.model }|\
       material_remaps.2 = { from = b\\models.model, to = a\\models.model }"
    )
  );

  Ok(())
}
