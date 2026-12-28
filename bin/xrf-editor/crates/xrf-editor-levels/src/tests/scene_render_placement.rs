use std::path::{Path, PathBuf};
use std::sync::Arc;

use xray_editable_level::{EditableCustomObject, EditableObjectTransform, EditableSceneObject};
use xray_editable_object::EditableObjectFile;
use xray_gamemtl::{GameMtlFile, GameMtlMaterial};
use xray_level_rawdata::{LevelBuildExport, LevelBuildExporter, LevelBuildImpostorLimit, LevelBuildSources};
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_fs::DirectorySource;
use xrf_math::Vector3d;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::RenderLevelSpawn;
use xrf_visual::convert_vector;
use xrf_world::WorldLevelSource;

use crate::scene::{SceneRenderSource, SceneSource, SelectedScene, ShownScenes};
use crate::tests::fixtures::{
  SCENE_GAME_MATERIAL, new_scenes, open_scene, scene_library_object, scene_part, write_scene, write_scene_object_file,
  write_scene_part,
};

// The two sides compose in different orders in `f32`.
const TOLERANCE: f32 = 1e-4;

#[test]
fn a_scene_object_stands_where_the_level_build_places_its_points() {
  let source: SceneSource = write_scene("scene_render/placement");
  // Turned about every axis and scaled unevenly, to reveal a row-major basis, a flipped angle sign or a one-sided
  // mirror.
  let transform: EditableObjectTransform = EditableObjectTransform {
    position: Vector3d::new(12.5, -3.0, 7.25),
    rotation: Vector3d::new(0.4, -1.1, 0.7),
    scale: Vector3d::new(2.0, 0.5, 1.5),
  };
  let object: EditableObjectFile = scene_library_object(&[
    [
      Vector3d::new(0.0, 0.0, 0.0),
      Vector3d::new(1.0, 0.2, 3.0),
      Vector3d::new(2.0, 0.0, 0.5),
    ],
    [
      Vector3d::new(-1.0, 1.5, 0.25),
      Vector3d::new(0.5, 2.0, -2.0),
      Vector3d::new(0.0, 1.0, 1.0),
    ],
  ]);

  write_scene_part(
    &source,
    "scene_object.part",
    scene_part(vec![EditableSceneObject {
      object: EditableCustomObject::new("shell_0000", transform),
      reference: String::from("levels\\placement\\shell"),
      flags: 0,
    }]),
  );
  write_scene_object_file(&source, "levels\\placement\\shell", &object);

  let assets: AssetMountState = AssetMountState::new();
  let opened: Arc<SessionSnapshot<SelectedScene>> = open_scene(&new_scenes(&assets), &assets, &source);
  let objects: PathBuf = Path::new(&source.path)
    .ancestors()
    .nth(2)
    .expect("the scene lies in a rawdata tree")
    .join(SceneSource::OBJECTS_DIRECTORY);
  let built: LevelBuildExport = LevelBuildExporter::export(
    &opened.scene,
    &LevelBuildSources {
      objects: Some(&DirectorySource::new(vec![objects])),
      game_materials: &GameMtlFile::new(vec![GameMtlMaterial::new(1, SCENE_GAME_MATERIAL)], Vec::new()),
      textures: None,
      shaders: None,
      impostor_limit: LevelBuildImpostorLimit::default(),
      held: None,
    },
  )
  .expect("the scene builds");
  let drawn: Arc<SceneRenderSource> = ShownScenes::default().get_source(Arc::clone(&opened), &assets);
  let spawn: RenderLevelSpawn = drawn.read_spawn().expect("the spawn reads");
  let placement: Mat4 = Mat4::from_cols_array(&spawn.objects[0].transform);
  let points: &[Vector3d] = &object.meshes.as_ref().expect("the object has a mesh")[0].points;

  assert_eq!(built.project.vertices.len(), points.len());

  for (point, placed) in points.iter().zip(&built.project.vertices) {
    // A model vertex is the point in renderer space.
    let model: Vector3d = convert_vector(point);
    let drawn: Vec3 = placement.transform_point3(Vec3::from(model));
    let expected: Vector3d = convert_vector(placed);

    assert!(
      Vector3d::from(drawn).distance(&expected) <= TOLERANCE,
      "point {point:?} is drawn at {drawn:?}, built at {placed:?}"
    );
  }
}
