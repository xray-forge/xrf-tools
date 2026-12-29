//! Commits to the files of a shown scene, which keeps its renderer scene.

use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::test::MockRuntime;
use tauri::{App, Manager, State};
use xray_editable_level::EditableSceneObject;
use xrf_collections::HashMap;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{SessionChange, SessionPart, SessionRootChange, SessionSnapshot};
use xrf_editor_render::WorldState;
use xrf_job::testing::create_test_pool;
use xrf_math::Vector3d;
use xrf_renderer_contract::{
  RenderLevelPart, RenderSceneFrame, RenderSceneId, RenderSceneUpdate, RenderViewportId, RenderWorld,
};
use xrf_streaming::LoadWorkers;
use xrf_vfs::{XraySearch, XrayTransaction};
use xrf_world::WorldLevelSource;

use crate::scene::{
  SceneDrawnObjectsPart, SceneRenderSource, SceneRenderSubscriber, SceneSource, SelectedScene, SelectedScenes,
  ShownScenes,
};
use crate::tests::fixtures::{
  ChangeLog, SCENE_NAME, Silence, create_application, list_ready_scenes, new_scenes, open_scene, scene_custom_object,
  scene_library_object, scene_part, write_scene, write_scene_object_file, write_scene_part,
};

const WAIT: Duration = Duration::from_secs(10);

const QUIET: Duration = Duration::from_millis(200);

const TABLE: &str = "statics\\table";

struct ShownScene {
  assets: AssetMountState,
  scenes: SelectedScenes,
  shown: ShownScenes,
  world: WorldState,
  log: ChangeLog,
  viewport: RenderViewportId,
  opened: Arc<SessionSnapshot<SelectedScene>>,
  source: Arc<SceneRenderSource>,
  scene: RenderSceneId,
}

impl ShownScene {
  fn show(source: &SceneSource) -> Self {
    let assets: AssetMountState = AssetMountState::new();
    let scenes: SelectedScenes = new_scenes(&assets);
    let shown: ShownScenes = ShownScenes::default();
    let world: WorldState = WorldState::new(LoadWorkers::new(Arc::new(create_test_pool(2))));
    let log: ChangeLog = ChangeLog::default();
    let viewport: RenderViewportId = RenderViewportId(1);

    assets.add_subscriber(SceneRenderSubscriber {
      scenes: scenes.clone(),
      shown: shown.clone(),
      world: world.clone(),
    });
    assets.add_subscriber(log.clone());

    let opened: Arc<SessionSnapshot<SelectedScene>> = open_scene(&scenes, &assets, source);
    let drawn: Arc<SceneRenderSource> = shown.get_source(Arc::clone(&opened), &assets);
    let scene: RenderSceneId = {
      let mut world = world.lock();

      world.attach(viewport, Box::new(Silence));
      world
        .show_level(viewport, Some(Arc::clone(&drawn) as Arc<dyn WorldLevelSource>))
        .expect("the scene shown")
    };
    let shown_scene: Self = Self {
      assets,
      scenes,
      shown,
      world,
      log,
      viewport,
      opened,
      source: drawn,
      scene,
    };
    let posted: Vec<RenderSceneUpdate> =
      shown_scene.advance_until(|posted| is_model_posted(posted) && is_helpers_posted(posted));

    assert!(is_model_posted(&posted), "the scene's model is compiled");
    assert!(is_helpers_posted(&posted), "the scene's helpers are read");

    shown_scene
  }

  fn write_object_file(&self, path: &str, bytes: impl Into<Vec<u8>>) -> SessionChange {
    let objects: XraySearch = self.assets.search(&self.opened.objects_roots).unwrap();

    self.commit(&objects, path, bytes)
  }

  fn write_scene_file(&self, path: &str, bytes: impl Into<Vec<u8>>) -> SessionChange {
    let roots: XraySearch = self.assets.search(&self.opened.roots).unwrap();

    self.commit(&roots, path, bytes)
  }

  fn commit(&self, search: &XraySearch, path: &str, bytes: impl Into<Vec<u8>>) -> SessionChange {
    self
      .assets
      .commit(&XrayTransaction::new(search).with_write(path, bytes).unwrap())
      .expect("the write commits");

    let mut changes: Vec<SessionChange> = self.log.drain();

    assert_eq!(changes.len(), 1, "{changes:?}");

    changes.remove(0)
  }

  fn advance_until(&self, is_posted: impl Fn(&[RenderSceneUpdate]) -> bool) -> Vec<RenderSceneUpdate> {
    let started: Instant = Instant::now();
    let mut posted: Vec<RenderSceneUpdate> = Vec::new();

    while !is_posted(&posted) && started.elapsed() <= WAIT {
      let frames: HashMap<RenderSceneId, RenderSceneFrame> =
        self.world.lock().advance_scenes(Instant::now(), HashMap::new());

      for mut frame in frames.into_values() {
        posted.append(&mut frame.updates);
      }

      std::thread::sleep(Duration::from_millis(2));
    }

    posted
  }

  fn advance_quietly(&self) -> Vec<RenderSceneUpdate> {
    let started: Instant = Instant::now();

    self.advance_until(|_| started.elapsed() > QUIET)
  }

  fn find_followed(&self) -> Arc<SceneRenderSource> {
    let next: Arc<SessionSnapshot<SelectedScene>> = self.scenes.require(self.opened.session_id).unwrap();
    let followed: Arc<SceneRenderSource> = self
      .shown
      .find_source(self.opened.session_id)
      .expect("the next source is drawn");

    assert!(next.revision > self.opened.revision);
    assert!(Arc::ptr_eq(followed.get_scene(), &next), "drawn from the next snapshot");
    assert!(
      followed.shares_textures_with(&self.source),
      "the textures resolved go on with the scene"
    );

    followed
  }

  fn get_asked_scene(&self) -> Option<RenderSceneId> {
    self.world.lock().get_asked_scene(self.viewport)
  }
}

fn is_model_posted(updates: &[RenderSceneUpdate]) -> bool {
  updates
    .iter()
    .any(|update| matches!(update, RenderSceneUpdate::AddModel { .. }))
}

fn is_helpers_posted(updates: &[RenderSceneUpdate]) -> bool {
  updates
    .iter()
    .any(|update| matches!(update, RenderSceneUpdate::SetPart(RenderLevelPart::Helpers(_))))
}

fn table(name: &str, x: f32) -> EditableSceneObject {
  EditableSceneObject {
    object: scene_custom_object(name, x),
    reference: String::from(TABLE),
    flags: 0,
  }
}

fn triangle(scale: f32) -> Vec<[Vector3d; 3]> {
  vec![[
    Vector3d::new(0.0, 0.0, 0.0),
    Vector3d::new(0.0, scale, 0.0),
    Vector3d::new(scale, 0.0, 0.0),
  ]]
}

fn write_table_scene(resource: &str) -> SceneSource {
  let source: SceneSource = write_scene(resource);

  write_scene_part(&source, "scene_object.part", scene_part(vec![table("table_0000", 0.0)]));
  write_scene_object_file(&source, TABLE, &scene_library_object(&triangle(1.0)));

  source
}

#[test]
fn a_commit_to_a_library_object_a_shown_scene_places_reloads_its_spawn_in_the_scene_shown() {
  let shown: ShownScene = ShownScene::show(&write_table_scene("scene_render_follow/library_object"));
  let change: SessionChange = shown.write_object_file(
    &format!("{TABLE}.object"),
    scene_library_object(&triangle(2.0)).write_to_bytes().unwrap(),
  );

  assert_eq!(change.root, SessionRootChange::Kept);
  assert!(change.stale_parts.contains(&SceneDrawnObjectsPart::NAME), "{change:?}");
  assert_eq!(shown.get_asked_scene(), Some(shown.scene), "the scene reloads in place");

  let followed: Arc<SceneRenderSource> = shown.find_followed();

  assert!(
    Arc::ptr_eq(&followed.get_scene().value, &shown.opened.value),
    "the scene itself was kept"
  );

  let posted: Vec<RenderSceneUpdate> = shown.advance_until(is_model_posted);
  let posted: Vec<RenderSceneUpdate> = posted.into_iter().chain(shown.advance_quietly()).collect();

  assert!(is_model_posted(&posted), "the changed object is compiled again");
  assert!(!is_helpers_posted(&posted), "the helpers stay as they were drawn");
}

#[test]
fn a_commit_moving_nothing_a_shown_scene_draws_moves_it_onto_the_next_snapshot_reloading_nothing() {
  let shown: ShownScene = ShownScene::show(&write_table_scene("scene_render_follow/unrelated"));
  let change: SessionChange = shown.write_object_file(
    "statics\\chair.object",
    scene_library_object(&triangle(1.0)).write_to_bytes().unwrap(),
  );

  assert_eq!(change.root, SessionRootChange::Kept);
  assert!(change.stale_parts.is_empty(), "{change:?}");
  assert_eq!(shown.get_asked_scene(), Some(shown.scene), "the scene stays");

  shown.find_followed();

  let posted: Vec<RenderSceneUpdate> = shown.advance_quietly();

  assert!(!is_model_posted(&posted), "no model is compiled again");
  assert!(!is_helpers_posted(&posted), "the helpers stay as they were drawn");
}

/// A part the scene is read again from may feed anything drawn, built or not, so everything is reloaded.
#[test]
fn a_shown_scene_read_again_reloads_everything_it_draws_in_the_scene_shown() {
  let shown: ShownScene = ShownScene::show(&write_table_scene("scene_render_follow/read_again"));
  let change: SessionChange = shown.write_scene_file(
    &format!("{SCENE_NAME}\\scene_object.part"),
    scene_part(vec![table("table_0000", 0.0), table("table_0001", 5.0)]),
  );

  assert_eq!(change.root, SessionRootChange::Derived);
  assert_eq!(shown.get_asked_scene(), Some(shown.scene), "the scene reloads in place");

  let followed: Arc<SceneRenderSource> = shown.find_followed();

  assert!(
    !Arc::ptr_eq(&followed.get_scene().value, &shown.opened.value),
    "the scene was read again"
  );

  let posted: Vec<RenderSceneUpdate> =
    shown.advance_until(|posted| is_model_posted(posted) && is_helpers_posted(posted));

  assert!(is_model_posted(&posted), "the scene's objects are compiled again");
  assert!(is_helpers_posted(&posted), "the scene's helpers are read again");
}

#[test]
fn a_show_holding_a_snapshot_a_commit_moved_past_draws_the_source_the_commit_moved_on() {
  let shown: ShownScene = ShownScene::show(&write_table_scene("scene_render_follow/late_show"));

  shown.write_object_file(
    &format!("{TABLE}.object"),
    scene_library_object(&triangle(2.0)).write_to_bytes().unwrap(),
  );

  let followed: Arc<SceneRenderSource> = shown.find_followed();
  // A show that took its snapshot before the commit and finishes after the follow.
  let late: Arc<SceneRenderSource> = shown.shown.get_source(Arc::clone(&shown.opened), &shown.assets);

  assert!(
    Arc::ptr_eq(&late, &followed),
    "the late show draws what the follow drew"
  );
}

#[test]
fn closing_a_scene_lets_its_renderer_scene_go_once_no_viewport_shows_it() {
  let source: SceneSource = write_scene("scene_render_follow/closed");
  let assets: AssetMountState = AssetMountState::new();
  let application: App<MockRuntime> = create_application(assets.clone());
  let world: State<'_, WorldState> = application.state();
  let scenes: State<'_, SelectedScenes> = application.state();
  let viewport: RenderViewportId = RenderViewportId(1);

  world.lock().attach(viewport, Box::new(Silence));

  let opened: Arc<SessionSnapshot<SelectedScene>> = open_scene(&scenes, &assets, &source);
  let drawn: Arc<SceneRenderSource> = application
    .state::<ShownScenes>()
    .get_source(Arc::clone(&opened), &assets);
  let scene: Option<RenderSceneId> = world
    .lock()
    .show_level(viewport, Some(drawn as Arc<dyn WorldLevelSource>));

  scenes.close(&[opened.session_id]);

  assert_eq!(list_ready_scenes(&world), [scene.expect("the scene shown")]);

  world.lock().show_level(viewport, None);

  assert!(list_ready_scenes(&world).is_empty());
}
