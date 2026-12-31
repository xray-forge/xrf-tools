//! Spawned visuals that authored glTF files draw.

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_gltf::json::Node;
use xrf_gltf::json::mesh::Mode;
use xrf_gltf::{GltfBuilder, GltfContent, GltfFormat};
use xrf_material::XrayTextureScope;
use xrf_material_xray_import::fixtures::FixtureTree;
use xrf_math::{Aabb, Vector3d};
use xrf_model_gltf_import::fixtures::{
  GltfClipFixture, GltfImageFixture, GltfPartFixture, GltfRiggedFixture, GltfTrackFixture,
};
use xrf_vfs::{
  XrayInputRecord, XrayLogicalPath, XrayLookupScope, XrayMountId, XrayMountMode, XrayRoots, XraySearch,
  XrayTransaction, XrayVfs, XrayVfsHost,
};
use xrf_visual::{AnimatedSkeleton, VisualSubmesh};

use crate::fixtures::mount_search;
use crate::visuals::{SpawnVisual, SpawnVisualReader, SpawnVisuals};

const NAME: &str = "dynamics\\box\\plank";
const VARIANT: &str = "dynamics\\box\\mossy_plank";

fn write(tree: &FixtureTree, part: GltfPartFixture, format: GltfFormat) -> XrfResult {
  write_content(tree, part.write(format, "plank")?, format)
}

fn write_content(tree: &FixtureTree, content: GltfContent, format: GltfFormat) -> XrfResult {
  let directory = tree.root().join("models/dynamics/box");
  let GltfContent { bytes, buffer } = content;

  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(directory.join(format!("plank.{}", format.get_extension())), bytes)?;

  if let Some(buffer) = buffer {
    xrf_fs::write(directory.join(buffer.path), buffer.bytes)?;
  }

  Ok(())
}

/// Writes a file at the place of X-Ray's box `name` that is no model.
fn write_ogf(tree: &FixtureTree, name: &str) -> XrfResult {
  let directory = tree.root().join("meshes/dynamics/box");

  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(directory.join(format!("{name}.ogf")), b"no model")?;

  Ok(())
}

/// Declares the plank in `file`, and a mossy one drawn from the plank's file.
fn write_definitions(tree: &FixtureTree, file: &str) -> XrfResult {
  let directory = tree.root().join("definitions/models/box");

  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(
    directory.join(file),
    "[model.dynamics.box.plank]\nsource = models\\dynamics\\box\\plank.glb\n\n\
     [model.dynamics.box.mossy_plank]\nsource = models\\dynamics\\box\\plank.glb\n\
     material_remaps.1 = { from = wood\\wood_planks\\models.model, to = wood\\moss\\models.lod }\n",
  )?;

  Ok(())
}

/// Opens `mods` over `game`.
fn open_over(mods: &FixtureTree, game: &FixtureTree) -> XrfResult<SpawnVisualReader> {
  let mut vfs: XrayVfs = XrayVfs::new();
  let first: XrayMountId = vfs.mount_directory("", mods.root())?;
  let second: XrayMountId = vfs.mount_directory("", game.root())?;
  let search: XraySearch = XraySearch::new(vfs)
    .with_search_path("mod", XrayLookupScope::only([first]))
    .with_search_path("game", XrayLookupScope::only([second]));

  Ok(SpawnVisualReader::new(
    Arc::new(SpawnVisuals::new()),
    search,
    XrayTextureScope::shared(),
  ))
}

fn get_texture(visual: &SpawnVisual) -> Option<&str> {
  visual.package.description.submeshes[0].texture_name.as_deref()
}

fn open(tree: &FixtureTree) -> SpawnVisualReader {
  SpawnVisualReader::new(
    Arc::new(SpawnVisuals::new()),
    mount_search(tree),
    XrayTextureScope::shared(),
  )
}

#[test]
fn draws_an_authored_model_of_either_form_by_the_name_of_a_visual() -> XrfResult {
  for format in GltfFormat::ALL {
    let tree: FixtureTree =
      FixtureTree::new(&format!("authored_visual_{}", format.get_extension())).with_texture("wood\\wood_planks");

    write(&tree, GltfPartFixture::default(), format)?;

    let reader: SpawnVisualReader = open(&tree);
    let visual: Arc<SpawnVisual> = reader.get(NAME)?;
    let part: &VisualSubmesh = &visual.package.description.submeshes[0];

    assert_eq!(part.texture_name.as_deref(), Some("wood\\wood_planks"));
    assert_eq!(part.shader_name.as_deref(), Some("models\\model"));
    assert_eq!(visual.surfaces.len(), 1);
    assert!(visual.textures.iter().any(|it| it.reference == "wood\\wood_planks"));
    assert!(visual.rest.is_none());
    assert!(reader.read_skeleton(NAME).is_err());
    assert!(reader.is_drawable(NAME));
    assert_eq!(
      reader.read_bounds(NAME)?,
      Aabb {
        min: Vector3d::new(-2.0, 0.0, 0.0),
        max: Vector3d::new(0.0, 1.0, 0.0),
      }
    );
  }

  Ok(())
}

#[test]
fn colours_a_part_by_the_picture_that_its_model_brings() -> XrfResult {
  let picture = |image: GltfImageFixture| GltfPartFixture {
    image: Some(image),
    ..GltfPartFixture::default()
  };
  let tree: FixtureTree = FixtureTree::new("authored_visual_image").with_texture("wood\\wood_planks");

  for format in GltfFormat::ALL {
    write(&tree, picture(GltfImageFixture::Inside(b"picture".to_vec())), format)?;

    let visual: Arc<SpawnVisual> = open(&tree).get(NAME)?;
    let path: String = format!("models\\dynamics\\box\\plank.{}", format.get_extension());
    let reference: String = format!("{path}#image0");

    assert_eq!(get_texture(&visual), Some(reference.as_str()));
    assert!(
      visual
        .textures
        .iter()
        .any(|it| it.reference == reference && it.logical_path.as_deref() == Some(path.as_str()))
    );
    // It shades as its material tells all the same.
    assert_eq!(visual.surfaces[0].textures, ["wood\\wood_planks"]);

    xrf_fs::remove_file(tree.root().join(path.replace('\\', "/")))?;
  }

  // One that is not there leaves the material its texture, as a reference to a texture does.
  for path in ["plank.png", "../../../textures/wood/wood_planks.dds"] {
    write(&tree, picture(GltfImageFixture::Named(path)), GltfFormat::Binary)?;
    assert_eq!(
      get_texture(&*open(&tree).get(NAME)?),
      Some("wood\\wood_planks"),
      "{path}"
    );
  }

  // The name of a file may be written with escapes, and in another case.
  write(
    &tree,
    picture(GltfImageFixture::Named("Old%20plank.png")),
    GltfFormat::Binary,
  )?;
  xrf_fs::write(tree.root().join("models/dynamics/box/old plank.png"), b"picture")?;
  assert_eq!(
    get_texture(&*open(&tree).get(NAME)?),
    Some("models\\dynamics\\box\\old plank.png#image")
  );

  // A variant is drawn with the texture of the material that it puts in.
  write_definitions(&tree, "plank.ltx")?;
  assert_eq!(get_texture(&*open(&tree).get(VARIANT)?), Some("wood\\moss"));

  Ok(())
}

#[test]
fn reads_the_bones_of_an_authored_model() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_bones");
  let model: GltfRiggedFixture = GltfRiggedFixture {
    shapes: vec![Node {
      name: Some(String::from("hit_box_lid")),
      ..Node::default()
    }],
    ..GltfRiggedFixture::default()
  };

  write_content(&tree, model.write(GltfFormat::Binary, "plank")?, GltfFormat::Binary)?;

  let reader: SpawnVisualReader = open(&tree);
  let visual: Arc<SpawnVisual> = reader.get(NAME)?;
  let skeleton: AnimatedSkeleton = reader.read_skeleton(NAME)?;

  assert_eq!(visual.package.description.bones.len(), 2);
  assert_eq!(
    visual.rest.as_ref().and_then(|it| it.find("lid")).map(|it| it.c),
    Some(Vector3d::new(0.0, 1.0, 0.0))
  );
  assert!(skeleton.get_bones()[1].shape.is_some());
  assert!(skeleton.list_motions().is_empty());

  Ok(())
}

#[test]
fn plays_the_clips_of_an_authored_model_and_stands_it_as_one_starts() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clips");
  let model: GltfRiggedFixture = GltfRiggedFixture {
    clips: vec![GltfClipFixture {
      name: Some("Idle"),
      tracks: vec![GltfTrackFixture {
        values: vec![[0.0, 3.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0]],
        ..GltfTrackFixture::default()
      }],
    }],
    ..GltfRiggedFixture::default()
  };

  write_content(&tree, model.write(GltfFormat::Binary, "plank")?, GltfFormat::Binary)?;

  let reader: SpawnVisualReader = open(&tree);
  let find_lid = |visual: &SpawnVisual| visual.rest.as_ref()?.find("lid").map(|it| it.c);

  assert_eq!(reader.read_skeleton(NAME)?.list_motions(), ["Idle"]);
  assert_eq!(find_lid(&*reader.get(NAME)?), Some(Vector3d::new(0.0, 3.0, 0.0)));
  // Without the clip, it stands in its bind pose.
  assert_eq!(
    find_lid(&*reader.get_posed(NAME, "open")?),
    Some(Vector3d::new(0.0, 1.0, 0.0))
  );

  Ok(())
}

#[test]
fn refuses_a_model_for_a_clip_that_only_one_with_bones_plays() -> XrfResult {
  // The format lets a clip have no name, and the game cannot find such a one.
  let nameless = || GltfClipFixture {
    name: None,
    tracks: vec![GltfTrackFixture {
      node: 0,
      ..GltfTrackFixture::default()
    }],
  };
  let rigid: FixtureTree = FixtureTree::new("authored_visual_rigid_clip");
  let mut builder: GltfBuilder = GltfBuilder::new("test");
  let part = GltfPartFixture::default().push_into(&mut builder);

  nameless().push_into(&mut builder, &[part]);
  write_content(
    &rigid,
    builder.into_content(part, GltfFormat::Binary, "plank")?,
    GltfFormat::Binary,
  )?;

  let reader: SpawnVisualReader = open(&rigid);

  assert!(reader.get(NAME)?.refusal.is_none());

  let boned: FixtureTree = FixtureTree::new("authored_visual_boned_clip");
  let model: GltfRiggedFixture = GltfRiggedFixture {
    clips: vec![nameless()],
    ..GltfRiggedFixture::default()
  };

  write_content(&boned, model.write(GltfFormat::Binary, "plank")?, GltfFormat::Binary)?;

  let reader: SpawnVisualReader = open(&boned);

  assert!(reader.get(NAME)?.refusal.is_some());
  assert!(reader.read_skeleton(NAME).is_err());

  Ok(())
}

#[test]
fn draws_an_authored_model_before_the_one_of_x_ray() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_first");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  // Not one that reads, so the authored file has to come first.
  write_ogf(&tree, "plank")?;

  assert!(open(&tree).get(NAME)?.refusal.is_none());

  Ok(())
}

#[test]
fn finds_a_model_beside_the_level_before_a_shared_authored_one() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_beside");
  let level: XrayLogicalPath = XrayLogicalPath::new("levels\\l01_escape")?;
  let beside = tree.root().join("levels/l01_escape/dynamics/box");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  xrf_fs::create_dir_all(&beside)?;
  xrf_fs::write(beside.join("plank.ogf"), b"no model")?;

  assert!(open(&tree).beside(Some(level.clone())).get(NAME).is_err());

  let content: GltfContent = GltfPartFixture::default().write(GltfFormat::Binary, "plank")?;

  xrf_fs::write(beside.join("plank.glb"), content.bytes)?;

  assert!(open(&tree).beside(Some(level)).get(NAME)?.refusal.is_none());

  Ok(())
}

#[test]
fn names_the_authored_model_that_a_file_of_x_ray_in_a_higher_root_hides() -> XrfResult {
  let game: FixtureTree = FixtureTree::new("authored_visual_hidden_game");
  let mods: FixtureTree = FixtureTree::new("authored_visual_hidden_mod");

  write(&game, GltfPartFixture::default(), GltfFormat::Binary)?;
  write_definitions(&game, "planks.ltx")?;
  write_ogf(&game, "plank")?;

  assert_eq!(open(&game).find_hidden_model(NAME), None, "ours is drawn");

  write_ogf(&mods, "mossy_plank")?;
  write_ogf(&mods, "barrel")?;

  let reader: SpawnVisualReader = open_over(&mods, &game)?;

  assert_eq!(
    reader.find_hidden_model(VARIANT).as_deref(),
    Some("definitions\\models\\box\\planks.ltx")
  );
  assert_eq!(reader.find_hidden_model(NAME), None);
  assert_eq!(reader.find_hidden_model("dynamics\\box\\barrel"), None, "none is ours");

  Ok(())
}

#[test]
fn names_the_file_that_a_definition_names_and_that_is_not_there() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_missing_source");

  write_definitions(&tree, "planks.ltx")?;

  let lost: Option<String> = open(&tree).find_missing_source(VARIANT);

  assert_eq!(lost.as_deref(), Some("models\\dynamics\\box\\plank.glb"));

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;

  let reader: SpawnVisualReader = open(&tree);

  assert_eq!(reader.find_missing_source(VARIANT), None);
  assert_eq!(reader.find_missing_source("dynamics\\box\\barrel"), None);

  Ok(())
}

#[test]
fn passes_over_an_authored_model_in_the_directory_of_x_ray() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_misplaced");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  xrf_fs::rename(tree.root().join("models"), tree.root().join("meshes"))?;

  assert!(!open(&tree).is_found(NAME));

  Ok(())
}

#[test]
fn draws_a_box_for_a_refused_model_and_tells_the_reason() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_refused");

  write(
    &tree,
    GltfPartFixture {
      mode: Mode::Lines,
      ..GltfPartFixture::default()
    },
    GltfFormat::Binary,
  )?;

  let reader: SpawnVisualReader = open(&tree);
  let visual: Arc<SpawnVisual> = reader.get(NAME)?;
  let error: String = visual.refusal.as_ref().expect("lines").to_string();

  assert!(
    error.contains(NAME) && error.contains("no list of triangles"),
    "{error}"
  );
  assert!(reader.is_drawable(NAME));
  assert!(reader.read_skeleton(NAME).is_err());
  assert!(visual.rest.is_none());

  // It collides as large as it is drawn.
  let box_bounds: Aabb = Aabb {
    min: Vector3d::new(-0.25, 0.0, -0.25),
    max: Vector3d::new(0.25, 0.5, 0.25),
  };
  let part: &VisualSubmesh = &visual.package.description.submeshes[0];

  assert_eq!(reader.read_bounds(NAME)?, box_bounds);
  assert_eq!(
    visual
      .package
      .description
      .computed_bounds
      .as_ref()
      .map(|it| it.bounding_box),
    Some(box_bounds)
  );
  assert_eq!(part.texture_name.as_deref(), Some("ed\\ed_not_existing_texture"));
  assert_eq!(part.shader_name.as_deref(), Some("models\\model"));

  Ok(())
}

#[test]
fn draws_a_variant_from_the_file_of_another_model_with_its_own_materials() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_variant").with_texture("wood\\moss");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  write_definitions(&tree, "planks.ltx")?;

  let reader: SpawnVisualReader = open(&tree);
  let visual: Arc<SpawnVisual> = reader.get(VARIANT)?;

  assert!(visual.refusal.is_none());
  assert_eq!(get_texture(&visual), Some("wood\\moss"));
  assert_eq!(
    visual.package.description.submeshes[0].shader_name.as_deref(),
    Some("models\\lod")
  );
  assert!(
    visual
      .textures
      .iter()
      .any(|it| it.reference == "wood\\moss" && it.logical_path.is_some())
  );
  assert_eq!(reader.read_bounds(VARIANT)?, reader.read_bounds(NAME)?);
  assert!(reader.is_found(VARIANT) && reader.is_drawable(VARIANT));
  assert_eq!(get_texture(&*reader.get(NAME)?), Some("wood\\wood_planks"));

  Ok(())
}

#[test]
fn draws_a_variant_before_the_model_of_x_ray_in_the_same_root() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_variant_first");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  write_definitions(&tree, "planks.ltx")?;
  write_ogf(&tree, "mossy_plank")?;

  assert_eq!(get_texture(&*open(&tree).get(VARIANT)?), Some("wood\\moss"));

  Ok(())
}

#[test]
fn a_mod_replaces_a_variant_by_a_file_of_its_name_or_the_file_it_is_drawn_from() -> XrfResult {
  let game: FixtureTree = FixtureTree::new("authored_visual_variant_game");
  let own: FixtureTree = FixtureTree::new("authored_visual_variant_own");
  let source: FixtureTree = FixtureTree::new("authored_visual_variant_source");

  write(&game, GltfPartFixture::default(), GltfFormat::Binary)?;
  write_definitions(&game, "planks.ltx")?;
  write_ogf(&own, "mossy_plank")?;
  write(
    &source,
    GltfPartFixture {
      positions: [[0.0, 0.0, 0.0], [8.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
      ..GltfPartFixture::default()
    },
    GltfFormat::Binary,
  )?;

  // The mod's own file is read, which is no model.
  assert!(open_over(&own, &game)?.get(VARIANT).is_err());

  let reader: SpawnVisualReader = open_over(&source, &game)?;

  assert_eq!(reader.read_bounds(VARIANT)?.min.x, -8.0);
  assert_eq!(get_texture(&*reader.get(VARIANT)?), Some("wood\\moss"));

  Ok(())
}

#[test]
fn a_variant_depends_on_the_definitions_it_was_found_by() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_variant_edited");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  write_definitions(&tree, "planks.ltx")?;

  let host: XrayVfsHost = XrayVfsHost::new(XrayVfs::new());
  let roots: XrayRoots = XrayRoots::one(tree.root().to_path_buf(), XrayMountMode::Directory);
  let read = || -> XrfResult<XrayInputRecord> {
    let record: XrayInputRecord = XrayInputRecord::new();
    let search: XraySearch = host.search(&roots)?.with_recording(&record);

    SpawnVisualReader::new(Arc::new(SpawnVisuals::new()), search, XrayTextureScope::shared()).get(VARIANT)?;

    Ok(record)
  };
  let is_current_after = |record: &XrayInputRecord, path: &str, text: &str| -> XrfResult<bool> {
    host.commit(&XrayTransaction::new(&host.search(&roots)?).with_write(path, text)?)?;

    Ok(record.is_current_in(host.search(&roots)?.get_vfs()))
  };
  let more: &str = "definitions\\models\\more.ltx";

  assert!(
    is_current_after(&read()?, "definitions\\more.ltx", "")?,
    "another directory"
  );
  assert!(
    !is_current_after(&read()?, more, "[model.more]\nsource = models\\more.glb\n")?,
    "a file was added"
  );
  assert!(
    !is_current_after(&read()?, more, "[model.more]\nsource = models\\other.glb\n")?,
    "a file was edited"
  );

  Ok(())
}

#[test]
fn draws_a_box_for_a_variant_of_a_file_that_is_not_there() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_variant_lost");

  write_definitions(&tree, "planks.ltx")?;

  let reader: SpawnVisualReader = open(&tree);
  let error: String = reader.get(VARIANT)?.refusal.as_ref().expect("no file").to_string();

  assert!(error.contains("plank.glb"), "{error}");
  assert!(reader.read_skeleton(VARIANT).is_err());

  Ok(())
}
