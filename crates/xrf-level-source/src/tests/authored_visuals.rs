//! Spawned visuals that authored glTF files draw.

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_gltf::json::Node;
use xrf_gltf::json::mesh::Mode;
use xrf_gltf::{GltfBuilder, GltfContent, GltfFormat};
use xrf_material::XrayTextureScope;
use xrf_material_xray_import::fixtures::FixtureTree;
use xrf_math::{Aabb, Vector3d};
use xrf_model_gltf_import::fixtures::{GltfClipFixture, GltfPartFixture, GltfRiggedFixture, GltfTrackFixture};
use xrf_vfs::XrayLogicalPath;
use xrf_visual::{AnimatedSkeleton, VisualSubmesh};

use crate::fixtures::mount_search;
use crate::visuals::{SpawnVisual, SpawnVisualReader, SpawnVisuals};

const NAME: &str = "dynamics\\box\\plank";

fn write(tree: &FixtureTree, part: GltfPartFixture, format: GltfFormat) -> XrfResult {
  write_content(tree, part.write(format, "plank")?, format)
}

fn write_content(tree: &FixtureTree, content: GltfContent, format: GltfFormat) -> XrfResult {
  let directory = tree.root().join("meshes/dynamics/box");
  let GltfContent { bytes, buffer } = content;

  xrf_fs::create_dir_all(&directory)?;
  xrf_fs::write(directory.join(format!("plank.{}", format.get_extension())), bytes)?;

  if let Some(buffer) = buffer {
    xrf_fs::write(directory.join(buffer.path), buffer.bytes)?;
  }

  Ok(())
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
  let ogf = tree.root().join("meshes/dynamics/box/plank.ogf");

  write(&tree, GltfPartFixture::default(), GltfFormat::Binary)?;
  // Not one that reads, so the authored file has to come first.
  xrf_fs::write(ogf, b"no model")?;

  assert!(open(&tree).get(NAME)?.refusal.is_none());

  Ok(())
}

#[test]
fn finds_a_model_beside_the_level_before_an_authored_one_of_the_shared_meshes() -> XrfResult {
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
