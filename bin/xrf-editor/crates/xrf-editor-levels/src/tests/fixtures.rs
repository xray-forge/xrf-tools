//! Shared test builders: Level Editor scenes on disk, a silent audio server, an application over the plugins, a log of
//! session changes and a silent viewport sink. Level builders are in `xrf_level_source::fixtures`.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use tauri::App;
use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use xray_editable_level::{
  EditableBuildParams, EditableCustomObject, EditableLevelCamera, EditableLevelFile, EditableLevelGuid,
  EditableLevelOptions, EditableObjectPart, EditableObjectTransform, EditableToolObject,
};
use xray_editable_object::{EditableObjectFile, EditableSurface, EditableSurfaceFaces};
use xray_level::LevelVertex;
use xray_object_rawdata::{LevelVisualGeometry, ObjectDecompiler, SurfaceDress};
use xray_shaders::{ShaderCompilerFile, ShaderCompilerShader};
use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};
use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetChangeEvent, AssetChangeSubscriber, AssetMountState};
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionChange, SessionDerived, SessionId, SessionScopes, SessionSnapshot};
use xrf_editor_render::WorldState;
use xrf_editor_render::plugin::RenderPlugin;
use xrf_engine_target::XrayEngineChoice;
use xrf_job::ExecutionRequest;
use xrf_math::{Vector2d, Vector3d};
use xrf_renderer_contract::{RenderSceneFeedback, RenderSceneId, RenderWorld};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayRevision, XrayRoots, XraySearch};
use xrf_world::{WorldEventSink, WorldViewportEvent};

use crate::plugin::LevelsPlugin;
use crate::scene::{OpenedScene, SceneGameData, SceneSource, SelectedScene, SelectedScenes};

/// GUID of every test scene and its parts (`labx8`'s).
pub(super) const SCENE_GUID: EditableLevelGuid = EditableLevelGuid {
  g0: 5065284203709945560,
  g1: 13177767572218497455,
};

/// Name of every test scene and its part directory.
pub(super) const SCENE_NAME: &str = "labx8";

/// Starts an audio server without a device, as the audio plugin does on a machine without one.
pub(super) fn silent_server() -> AudioServer {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());

  AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the audio control starts")
}

/// Creates a rawdata tree under `resource` with a scene `labx8` that has only its `.level`, as the CoP SDK editor saves
/// a new scene.
pub(super) fn write_scene(resource: &str) -> SceneSource {
  let levels: PathBuf = GeneratedResources::create_dir(resource)
    .expect("the tree is made")
    .join("rawdata")
    .join("levels");
  let level: EditableLevelFile = EditableLevelFile::new(
    &SCENE_GUID,
    &EditableLevelOptions::new(SCENE_NAME, EditableLevelOptions::SINGLE_PLAYER),
    &EditableBuildParams::DEFAULT,
    &EditableLevelCamera::default(),
    "owner",
    0,
  );
  let path: PathBuf = levels.join(format!("{SCENE_NAME}.{}", EditableLevelFile::EXTENSION));

  xrf_fs::create_dir_all(levels.join(SCENE_NAME)).expect("the part directory is made");
  xrf_fs::write(&path, level.write_to_bytes().expect("the .level writes")).expect("the .level is written");

  SceneSource {
    path: path.to_string_lossy().into_owned(),
  }
}

/// Writes `bytes` as the scene's part file `file`.
pub(super) fn write_scene_part(source: &SceneSource, file: &str, bytes: impl AsRef<[u8]>) {
  let parts: PathBuf = Path::new(&source.path).with_extension("");

  xrf_fs::write(parts.join(file), bytes).expect("the part is written");
}

/// Writes a placeholder library object at `reference` into the tree's `objects` directory.
pub(super) fn write_scene_library_object(source: &SceneSource, reference: &str) {
  let path: PathBuf = scene_object_path(source, reference);

  xrf_fs::create_dir_all(path.parent().expect("an object lies in a directory"))
    .expect("the object's directory is made");
  xrf_fs::write(path, "object").expect("the object is written");
}

/// Writes `object` as the library object at `reference` into the tree's `objects` directory.
pub(super) fn write_scene_object_file(source: &SceneSource, reference: &str, object: &EditableObjectFile) {
  let path: PathBuf = scene_object_path(source, reference);

  xrf_fs::create_dir_all(path.parent().expect("an object lies in a directory"))
    .expect("the object's directory is made");
  object.write_to_path(&path).expect("the object is written");
}

/// Returns the path of the library object `reference`, a `\`-separated X-Ray path, in the tree's `objects` directory,
/// with a directory per component on every system.
fn scene_object_path(source: &SceneSource, reference: &str) -> PathBuf {
  let mut path: PathBuf = Path::new(&source.path)
    .parent()
    .and_then(Path::parent)
    .expect("the scene lies in a rawdata tree")
    .join(SceneSource::OBJECTS_DIRECTORY);

  path.extend(reference.split('\\'));
  path.as_mut_os_string().push(".object");

  path
}

/// Creates a static library object of `triangles`, with one `models\model` wood surface of game material
/// [`SCENE_GAME_MATERIAL`], as level visuals decompile.
pub(super) fn scene_library_object(triangles: &[[Vector3d; 3]]) -> EditableObjectFile {
  let vertices: Vec<LevelVertex> = triangles
    .iter()
    .flat_map(|[a, b, c]| {
      let cross: Vector3d = (b - a).cross(&(c - a));
      let normal: Vector3d = &cross / cross.length();

      [(a, 0.0, 0.0), (b, 1.0, 0.0), (c, 0.0, 1.0)].map(|(position, u, v)| LevelVertex {
        position: *position,
        normal,
        tangent: None,
        binormal: None,
        texture_coordinate: Vector2d::new(u, v),
        lightmap_coordinate: None,
        color: None,
        hemi: 0,
      })
    })
    .collect();

  ObjectDecompiler::decompile_level_geometry(&[LevelVisualGeometry {
    texture: String::from("wood\\wood_planks"),
    shader: String::from("models\\model"),
    dress: SurfaceDress {
      compiler_shader: String::from(SurfaceDress::DEFAULT_SETTING),
      game_material: String::from(SCENE_GAME_MATERIAL),
    },
    indices: (0..vertices.len() as u16).collect(),
    vertices,
  }])
  .expect("the triangles decompile into an object")
  .object
}

pub(super) const SCENE_GAME_MATERIAL: &str = "materials\\stone";

/// Compiler shader of a tree's collision hull, which collides but is not drawn.
pub(super) const COLLISION_COMPILER_SHADER: &str = "flora\\flora_collision";

/// Creates a compiler shader library of `default`, drawn and colliding, and [`COLLISION_COMPILER_SHADER`].
pub(super) fn compiler_library() -> ShaderCompilerFile {
  let shader = |name: &str, flags: u32| ShaderCompilerShader {
    name: String::from(name),
    name_trailing: vec![0; ShaderCompilerShader::NAME_SIZE - name.len()],
    flags,
    vertex_translucency: 0.0,
    vertex_ambient: 0.0,
    lightmap_density: 1.0,
  };

  ShaderCompilerFile {
    shaders: vec![
      shader(
        SurfaceDress::DEFAULT_SETTING,
        ShaderCompilerShader::COLLISION | ShaderCompilerShader::RENDERING,
      ),
      shader(COLLISION_COMPILER_SHADER, ShaderCompilerShader::COLLISION),
    ],
  }
}

/// Creates a ground unit square from [`scene_library_object`], with its second triangle on a `hull` surface of
/// `compiler_shader`.
pub(super) fn scene_parted_object(compiler_shader: &str) -> EditableObjectFile {
  let [a, b, c, d] = [
    Vector3d::new(0.0, 0.0, 0.0),
    Vector3d::new(1.0, 0.0, 0.0),
    Vector3d::new(1.0, 0.0, 1.0),
    Vector3d::new(0.0, 0.0, 1.0),
  ];
  let mut object: EditableObjectFile = scene_library_object(&[[a, c, b], [a, d, c]]);
  let surfaces: &mut Vec<EditableSurface> = object.surfaces.as_mut().expect("the object has surfaces");
  let hull: EditableSurface = EditableSurface {
    name: String::from("hull"),
    compiler_shader: String::from(compiler_shader),
    ..surfaces[0].clone()
  };
  let drawn: String = surfaces[0].name.clone();

  surfaces.push(hull);

  for mesh in object.meshes.iter_mut().flatten() {
    let moved: Vec<u32> = mesh.surface_faces[0].faces.split_off(1);

    mesh.surface_faces.push(EditableSurfaceFaces {
      surface: String::from("hull"),
      faces: moved,
    });
    assert_eq!(mesh.surface_faces[0].surface, drawn);
  }

  object
}

/// Creates the text part of tool `T` with `objects` and the test scene's GUID.
pub(super) fn scene_part<T: EditableToolObject>(objects: Vec<T>) -> Vec<u8> {
  EditableObjectPart::new(SCENE_GUID, objects)
    .to_text_part()
    .and_then(|part| part.write_to_bytes())
    .expect("the part writes")
}

/// Creates an object named `name` at `x` along the first axis.
pub(super) fn scene_custom_object(name: &str, x: f32) -> EditableCustomObject {
  EditableCustomObject::new(
    name,
    EditableObjectTransform {
      position: Vector3d::new(x, 2.0, 3.0),
      ..EditableObjectTransform::default()
    },
  )
}

/// Creates the plugin's scenes, read again inside the commit itself, so a commit's effect is visible once it returns.
pub(super) fn new_scenes(assets: &AssetMountState) -> SelectedScenes {
  SelectedScenes::new("scene", &SessionScopes::default()).with_derivation(assets, OpenedScene::derive)
}

/// Reads the scene at `source` as an open does, without opening it.
pub(super) fn read_scene(assets: &AssetMountState, source: &SceneSource) -> TauriResult<SessionDerived<SelectedScene>> {
  let roots: XrayRoots = source.get_roots().expect("the scene lies in a directory");
  let search: XraySearch = assets.search(&roots).expect("the scene's directory mounts");

  OpenedScene {
    source: source.clone(),
    objects_roots: source.get_objects_roots(None),
    game: SceneGameData {
      roots: source.get_game_roots(None),
      is_dltx: false,
      engine: XrayEngineChoice::Auto,
    },
  }
  .read(search)
}

/// Opens the scene at `source` as one more handle of `scenes`, as `levels|open_scene` does, with the default objects
/// and game data roots.
pub(super) fn open_scene(
  scenes: &SelectedScenes,
  assets: &AssetMountState,
  source: &SceneSource,
) -> Arc<SessionSnapshot<SelectedScene>> {
  let roots: XrayRoots = source.get_roots().expect("the scene lies in a directory");
  let revision: XrayRevision = assets
    .search(&roots)
    .expect("the scene's directory mounts")
    .get_vfs()
    .get_revision();
  let opened: SessionDerived<SelectedScene> = read_scene(assets, source).expect("the scene opens");

  scenes
    .begin_fixture_open(SessionId::generate())
    .unwrap()
    .commit_fixture(opened, revision)
    .unwrap()
}

/// Log of the session changes a subscriber received, in order.
#[derive(Clone, Default)]
pub(super) struct ChangeLog {
  taken: Arc<Mutex<Vec<SessionChange>>>,
}

impl ChangeLog {
  pub(super) fn list(&self) -> Vec<SessionChange> {
    self.taken.lock().unwrap().clone()
  }

  pub(super) fn drain(&self) -> Vec<SessionChange> {
    std::mem::take(&mut *self.taken.lock().unwrap())
  }
}

impl AssetChangeSubscriber for ChangeLog {
  fn take_change(&self, _: &AssetMountState, event: &AssetChangeEvent) {
    self.taken.lock().unwrap().extend(event.sessions.iter().cloned());
  }
}

/// World event sink of a viewport that ignores every event.
pub(super) struct Silence;

impl WorldEventSink for Silence {
  fn send(&self, _: WorldViewportEvent) {}
}

/// Builds an application over `assets` with the render and levels plugins set up.
pub(super) fn create_application(assets: AssetMountState) -> App<MockRuntime> {
  mock_builder()
    .manage(SessionScopes::default())
    .manage(assets)
    .manage(ExecutionState::new(ExecutionRequest::Auto).expect("the pool starts"))
    // The audio plugin manages this before the domain plugins set up.
    .manage(silent_server())
    .plugin(RenderPlugin::init())
    .plugin(LevelsPlugin::init())
    .build(mock_context(noop_assets()))
    .expect("the plugins set up")
}

/// Reports every scene of `world` ready and returns those it still holds.
pub(super) fn list_ready_scenes(world: &WorldState) -> Vec<RenderSceneId> {
  let mut world = world.lock();
  let feedback: HashMap<RenderSceneId, RenderSceneFeedback> = world
    .advance_scenes(Instant::now(), HashMap::new())
    .into_keys()
    .map(|id| {
      let ready: RenderSceneFeedback = RenderSceneFeedback {
        has_been_ready: true,
        ..RenderSceneFeedback::default()
      };

      (id, ready)
    })
    .collect();

  world.advance_scenes(Instant::now(), feedback).into_keys().collect()
}
