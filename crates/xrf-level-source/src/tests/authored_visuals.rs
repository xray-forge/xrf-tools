//! Spawned visuals that authored glTF files draw.

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_gltf::json::Node;
use xrf_gltf::json::mesh::Mode;
use xrf_gltf::{GltfBuilder, GltfContent, GltfFormat};
use xrf_job::parallel::prelude::*;
use xrf_job::testing::create_test_pool;
use xrf_material_xray_import::XrayTextureScope;
use xrf_material_xray_import::fixtures::FixtureTree;
use xrf_math::{Aabb, Vector3d};
use xrf_model_gltf_import::fixtures::{
  GltfClipFixture, GltfImageFixture, GltfPartFixture, GltfRiggedFixture, GltfTrackFixture,
};
use xrf_vfs::{
  XrayInputRecord, XrayLogicalPath, XrayLookupScope, XrayMountId, XrayMountMode, XrayRoots, XraySearch,
  XrayTransaction, XrayVfs, XrayVfsHost,
};
use xrf_visual::{AnimatedSkeleton, AnimationClip, VisualSubmesh};

use crate::fixtures::mount_search;
use crate::visuals::{BindPoseVisual, SpawnVisual, SpawnVisualReader, SpawnVisuals};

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
fn reads_a_picture_of_a_model_whatever_is_wrong_with_its_clips() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_bind_pose");
  let model: GltfRiggedFixture = GltfRiggedFixture {
    // A clip needs a name, so the model is refused as a visual.
    clips: vec![GltfClipFixture {
      name: None,
      tracks: vec![GltfTrackFixture::default()],
    }],
    ..GltfRiggedFixture::default()
  };

  write_content(&tree, model.write(GltfFormat::Binary, "plank")?, GltfFormat::Binary)?;
  write_definitions(&tree, "planks.ltx")?;

  let get_texture = |visual: &BindPoseVisual| visual.package.description.submeshes[0].texture_name.clone();
  let visual: BindPoseVisual = open(&tree).read_bind_pose(VARIANT)?;
  let skeleton: &AnimatedSkeleton = visual.skeleton.as_deref().expect("bones");

  assert_eq!(skeleton.count_bones(), 2);
  assert!(skeleton.list_motions().is_empty());
  assert_eq!(get_texture(&visual).as_deref(), Some("wood\\moss"));
  // The box that stands for a refused visual has other bounds.
  assert_ne!(open(&tree).read_bind_pose_bounds(NAME)?, open(&tree).read_bounds(NAME)?);

  // The file alone has the material that it names.
  let path: XrayLogicalPath = XrayLogicalPath::new("models\\dynamics\\box\\plank.glb")?;

  assert_eq!(
    get_texture(&open(&tree).read_gltf_bind_pose(&path)?).as_deref(),
    Some("wood\\wood_planks")
  );

  write(
    &tree,
    GltfPartFixture {
      mode: Mode::Lines,
      ..GltfPartFixture::default()
    },
    GltfFormat::Binary,
  )?;

  assert!(open(&tree).read_bind_pose(NAME).is_err());
  assert!(open(&tree).read_bind_pose_bounds(NAME).is_err());
  assert!(open(&tree).read_gltf_bind_pose(&path).is_err());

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

  assert_eq!(open(&game).get_files().find_hidden_model(NAME), None, "ours is drawn");

  write_ogf(&mods, "mossy_plank")?;
  write_ogf(&mods, "barrel")?;

  let reader: SpawnVisualReader = open_over(&mods, &game)?;

  assert_eq!(
    reader.get_files().find_hidden_model(VARIANT).as_deref(),
    Some("definitions\\models\\box\\planks.ltx")
  );
  assert_eq!(reader.get_files().find_hidden_model(NAME), None);
  assert_eq!(
    reader.get_files().find_hidden_model("dynamics\\box\\barrel"),
    None,
    "none is ours"
  );

  Ok(())
}

#[test]
fn names_the_file_that_a_definition_names_and_that_is_not_there() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_missing_source");

  write_definitions(&tree, "planks.ltx")?;

  let lost: Option<String> = open(&tree).get_files().find_missing_source(VARIANT);

  assert_eq!(lost.as_deref(), Some("models\\dynamics\\box\\plank.glb"));

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;

  let reader: SpawnVisualReader = open(&tree);

  assert_eq!(reader.get_files().find_missing_source(VARIANT), None);
  assert_eq!(reader.get_files().find_missing_source("dynamics\\box\\barrel"), None);

  Ok(())
}

#[test]
fn passes_over_an_authored_model_in_the_directory_of_x_ray() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_misplaced");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  xrf_fs::rename(tree.root().join("models"), tree.root().join("meshes"))?;

  assert!(!open(&tree).get_files().is_found(NAME));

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
  assert!(reader.get_files().is_found(VARIANT) && reader.is_drawable(VARIANT));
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

/// Writes `clips` with the bones of the plank, as `models\dynamics\box\<file>`.
fn write_clips(tree: &FixtureTree, file: &str, clips: Vec<GltfClipFixture>) -> XrfResult {
  let model: GltfRiggedFixture = GltfRiggedFixture {
    clips,
    ..GltfRiggedFixture::default()
  };
  let directory = tree.root().join("models/dynamics/box");

  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(directory.join(file), model.write(GltfFormat::Binary, "clips")?.bytes)?;

  Ok(())
}

/// Creates a clip that holds the lid at `height` metres.
fn hold_lid(name: &'static str, height: f32) -> GltfClipFixture {
  GltfClipFixture {
    name: Some(name),
    tracks: vec![GltfTrackFixture {
      values: vec![[0.0, height, 0.0, 0.0]; 2],
      ..GltfTrackFixture::default()
    }],
  }
}

/// Declares the plank and a mossy one of the same file, which play the sets `played`, and the set of each of `sets`: its
/// name and its other lines.
fn write_animated(tree: &FixtureTree, played: &str, sets: &[(&str, &str)]) -> XrfResult {
  let directory = tree.root().join("definitions/models");
  let mut text: String = String::from(
    "[rig.box.masks]\nbase = [body]\ntop = [lid]\n\n[rig.box.bones]\nbody.joint.kind = rigid\nlid.joint.kind = rigid\n",
  );

  for name in ["plank", "mossy_plank"] {
    text.push_str(&format!(
      "\n[model.dynamics.box.{name}]\nsource = models\\dynamics\\box\\plank.glb\nrig = box\nclip_sets = {played}\n"
    ));
  }

  for (name, lines) in sets {
    text.push_str(&format!(
      "\n[clip_set.{name}]\nblend_in = 0.1\nblend_out = 0.1\n{lines}\n"
    ));
  }

  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(directory.join("box.ltx"), text)?;

  Ok(())
}

/// Returns how high `motion` holds the lid.
fn find_height(skeleton: &AnimatedSkeleton, motion: &str) -> Option<f32> {
  skeleton.pose_start(motion)?.find("lid").map(|it| it.c.y)
}

#[test]
fn plays_the_clip_sets_of_its_definition_the_first_with_a_clip_winning() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clip_sets");

  write_clips(&tree, "plank.glb", vec![hold_lid("Own", 2.0), hold_lid("shut", 3.0)])?;
  write_clips(
    &tree,
    "lids.glb",
    vec![hold_lid("lid_idle", 4.0), hold_lid("lid_shut", 5.0)],
  )?;
  write_clips(&tree, "more.glb", vec![hold_lid("idle", 6.0), hold_lid("turn", 7.0)])?;
  write_animated(
    &tree,
    "[box.lids, box]",
    &[
      (
        "box.lids",
        "source = models\\dynamics\\box\\lids.glb\nprefix = lid_\nmask = top",
      ),
      ("box.all", "source = models\\dynamics\\box\\more.glb\nspeed = 2"),
    ],
  )?;

  let reader: SpawnVisualReader = open(&tree);
  let skeleton: AnimatedSkeleton = reader.read_skeleton(NAME)?;

  assert_eq!(skeleton.list_motions(), ["Own", "shut", "idle", "turn"]);
  assert_eq!(find_height(&skeleton, "shut"), Some(3.0), "its own file comes first");
  assert_eq!(find_height(&skeleton, "idle"), Some(4.0));
  assert_eq!(find_height(&skeleton, "turn"), Some(7.0));
  assert_eq!(skeleton.find_clip_info("turn").map(|it| it.speed), Some(2.0));

  // The first of the rig's masks is that of the body, and the clip moves the second.
  let idle: AnimationClip = skeleton.find_clip("idle").expect("a clip of the first set");

  assert!(!idle.covers(Some(0)) && idle.covers(Some(1)));
  // It is drawn as the first frame of the same clip has it.
  assert_eq!(
    reader
      .get(NAME)?
      .rest
      .as_ref()
      .and_then(|it| it.find("lid"))
      .map(|it| it.c.y),
    Some(4.0)
  );

  Ok(())
}

#[test]
fn reads_the_clips_that_models_share_once() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clips_shared");
  let place: &str = "source = models\\dynamics\\box\\lids.glb";

  write_clips(&tree, "plank.glb", Vec::new())?;
  write_clips(&tree, "lids.glb", vec![hold_lid("idle", 4.0)])?;
  write_animated(&tree, "[lids]", &[("lids", place)])?;

  let reader: SpawnVisualReader = open(&tree);

  assert_eq!(find_height(&reader.read_skeleton(NAME)?, "idle"), Some(4.0));
  xrf_fs::remove_file(tree.root().join("models/dynamics/box/lids.glb"))?;
  assert_eq!(find_height(&reader.read_skeleton(VARIANT)?, "idle"), Some(4.0));

  Ok(())
}

#[test]
fn reads_shared_clip_sets_in_their_order_on_a_pool_and_outside_any() -> XrfResult {
  const CLIPS: [&str; 6] = ["first", "second", "third", "fourth", "fifth", "sixth"];

  let tree: FixtureTree = FixtureTree::new("authored_visual_clips_workers");
  let places: Vec<String> = CLIPS
    .iter()
    .map(|it| format!("source = models\\dynamics\\box\\{it}.glb"))
    .collect();
  let sets: Vec<(&str, &str)> = CLIPS.into_iter().zip(places.iter().map(String::as_str)).collect();

  write_clips(&tree, "plank.glb", Vec::new())?;

  for clip in CLIPS {
    write_clips(&tree, &format!("{clip}.glb"), vec![hold_lid(clip, 4.0)])?;
  }

  write_animated(&tree, &format!("[{}]", CLIPS.join(", ")), &sets)?;

  let reader: SpawnVisualReader = open(&tree);
  let motions: Vec<Vec<String>> = create_test_pool(3).install(|| {
    [NAME, VARIANT, NAME, VARIANT]
      .par_iter()
      .map(|name| {
        Ok(
          reader
            .read_skeleton(name)?
            .list_motions()
            .into_iter()
            .map(String::from)
            .collect(),
        )
      })
      .collect::<XrfResult<_>>()
  })?;

  assert!(motions.iter().all(|it| *it == CLIPS), "{motions:?}");
  assert_eq!(
    open(&tree).read_skeleton(NAME)?.list_motions(),
    CLIPS,
    "outside any pool"
  );

  Ok(())
}

#[test]
fn plays_its_own_file_as_a_set_says_when_one_is_of_it() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clips_own");

  write_clips(
    &tree,
    "plank.glb",
    vec![hold_lid("box_idle", 4.0), hold_lid("lost", 5.0)],
  )?;
  write_animated(
    &tree,
    "[box]",
    &[(
      "box",
      "source = Models/dynamics/box/plank.glb\nprefix = box_\nloop = true",
    )],
  )?;

  let skeleton: AnimatedSkeleton = open(&tree).read_skeleton(NAME)?;

  assert_eq!(skeleton.list_motions(), ["idle"]);
  assert_eq!(
    skeleton.find_clip_info("idle").map(|it| it.is_stopped_at_end),
    Some(false)
  );

  Ok(())
}

#[test]
fn a_model_drawn_from_a_pool_reads_each_of_its_files_once() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clips_pooled");

  write_clips(&tree, "plank.glb", vec![hold_lid("turn", 2.0)])?;
  write_clips(&tree, "lids.glb", vec![hold_lid("idle", 4.0)])?;
  write_animated(
    &tree,
    "[own, lids]",
    &[
      ("own", "source = models\\dynamics\\box\\plank.glb"),
      ("lids", "source = models\\dynamics\\box\\lids.glb"),
    ],
  )?;

  let host: XrayVfsHost = XrayVfsHost::new(XrayVfs::new().with_read_trace());
  let search: XraySearch = host.search(&XrayRoots::one(tree.root().to_path_buf(), XrayMountMode::Directory))?;
  let reader: SpawnVisualReader =
    SpawnVisualReader::new(Arc::new(SpawnVisuals::new()), search, XrayTextureScope::shared());
  let visual: Arc<SpawnVisual> = create_test_pool(2).install(|| reader.get(NAME))?;

  assert_eq!(
    visual.rest.as_ref().and_then(|it| it.find("lid")).map(|it| it.c.y),
    Some(4.0)
  );

  let vfs: Arc<XrayVfs> = host.get_vfs();
  let reads = vfs.get_read_trace().expect("the trace").get_summary(0);

  assert_eq!((reads.paths, reads.reads), (3, 3), "the definition and two models");

  Ok(())
}

#[test]
fn draws_a_model_without_the_clip_sets_that_do_not_read() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clips_refused");

  write_clips(&tree, "plank.glb", Vec::new())?;
  write_clips(&tree, "twice.glb", vec![hold_lid("turn", 1.0), hold_lid("Turn", 1.0)])?;
  write_clips(&tree, "lids.glb", vec![hold_lid("idle", 4.0)])?;
  write_animated(
    &tree,
    "[lost, twice, masked, lids]",
    &[
      ("lost", "source = models\\dynamics\\box\\lost.glb"),
      ("twice", "source = models\\dynamics\\box\\twice.glb"),
      ("masked", "source = models\\dynamics\\box\\lids.glb\nmask = legs"),
      ("lids", "source = models\\dynamics\\box\\lids.glb"),
    ],
  )?;

  let reader: SpawnVisualReader = open(&tree);

  assert!(reader.get(NAME)?.refusal.is_none());
  assert_eq!(reader.read_skeleton(NAME)?.list_motions(), ["idle"]);

  Ok(())
}

#[test]
fn refuses_a_model_whose_own_clips_do_not_read_as_a_set_says() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clips_own_refused");

  write_clips(&tree, "plank.glb", vec![hold_lid("idle", 4.0)])?;
  write_animated(
    &tree,
    "[box]",
    &[("box", "source = models\\dynamics\\box\\plank.glb\nmask = legs")],
  )?;

  let reader: SpawnVisualReader = open(&tree);
  let error: String = reader.get(NAME)?.refusal.as_ref().expect("no such mask").to_string();

  assert!(error.contains("the mask legs"), "{error}");
  assert!(reader.read_skeleton(NAME).is_err());

  Ok(())
}

#[test]
fn gives_the_bones_of_a_model_what_its_own_rig_tells() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_rigs");
  let directory = tree.root().join("definitions/models");

  write_clips(&tree, "plank.glb", Vec::new())?;
  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(
    directory.join("box.ltx"),
    "[rig.wood.bones]\nbody.joint.kind = rigid\nlid = { surface = objects\\wood, mass = 2 }\n\
     lid.joint = { kind = ball, angular_limit_x = [0, 90] }\n\n\
     [rig.stone.bones]\nbody.joint.kind = rigid\nlid = { surface = objects\\stone, mass = 9 }\n\
     lid.joint.kind = rigid\n\n\
     [model.dynamics.box.plank]\nsource = models\\dynamics\\box\\plank.glb\nrig = wood\n\n\
     [model.dynamics.box.mossy_plank]\nsource = models\\dynamics\\box\\plank.glb\nrig = stone\n",
  )?;

  let reader: SpawnVisualReader = open(&tree);
  let describe = |name: &str| -> XrfResult<(String, f32, bool)> {
    let skeleton: AnimatedSkeleton = reader.read_skeleton(name)?;
    let lid = &skeleton.get_bones()[1];

    Ok((lid.surface.clone(), lid.mass, lid.joint.is_some()))
  };

  assert_eq!(describe(NAME)?, (String::from("objects\\wood"), 2.0, true));
  assert_eq!(describe(VARIANT)?, (String::from("objects\\stone"), 9.0, false));

  Ok(())
}

#[test]
fn moves_the_bones_that_the_rig_of_each_model_has_in_a_mask() -> XrfResult {
  let tree: FixtureTree = FixtureTree::new("authored_visual_clips_rigs");
  let definitions = tree.root().join("definitions/models/box.ltx");

  write_clips(&tree, "plank.glb", Vec::new())?;
  write_clips(&tree, "lids.glb", vec![hold_lid("idle", 4.0)])?;
  write_animated(
    &tree,
    "[lids]",
    &[("lids", "source = models\\dynamics\\box\\lids.glb\nmask = top")],
  )?;

  // The other model calls the body its top.
  let text: String = xrf_fs::read_to_string(&definitions)?;
  let (first, second) = text.split_once("[model.dynamics.box.mossy_plank]").expect("two models");

  xrf_fs::write(
    &definitions,
    format!(
      "{first}[model.dynamics.box.mossy_plank]{}\n[rig.other.masks]\nbase = [lid]\ntop = [body]\n\n\
       [rig.other.bones]\nbody.joint.kind = rigid\nlid.joint.kind = rigid\n",
      second.replacen("rig = box", "rig = other", 1)
    ),
  )?;

  let reader: SpawnVisualReader = open(&tree);
  let is_lid_moved = |name: &str| -> XrfResult<bool> {
    let skeleton: AnimatedSkeleton = reader.read_skeleton(name)?;
    let idle: AnimationClip = skeleton.find_clip("idle").expect("a clip of the set");

    Ok(skeleton.pose_partitions(|it| idle.covers(it).then_some((&idle, 0.0))) != skeleton.pose_partitions(|_| None))
  };

  assert!(is_lid_moved(NAME)?);
  assert!(
    !is_lid_moved(VARIANT)?,
    "the clip keys the lid alone, which is not in its mask here"
  );

  Ok(())
}
