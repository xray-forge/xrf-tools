//! Commits to the files of an open level and of its parts.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tauri::test::MockRuntime;
use tauri::{App, Manager, State};
use xray_level::{LevelGeomFile, LevelHeaderChunk, LevelShadersChunk, LevelVisualsChunk};
use xrf_collections::HashMap;
use xrf_dltx::DltxDialect;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::{
  SessionChange, SessionDerived, SessionId, SessionPart, SessionRootChange, SessionScopes, SessionSnapshot,
};
use xrf_editor_render::{ViewportShows, WorldState};
use xrf_engine_target::{XrayEngine, XrayEngineResolution};
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_level_presentation::{LevelAudio, LevelParticlesPart, LevelRenderParts, LevelRenderSource};
use xrf_level_source::{
  LevelDetailsPart, LevelEnvironment, LevelEnvironmentPart, LevelGeometryPart, LevelLightsPart, LevelMapPart,
  LevelObjectMotionsPart, LevelSectionsPart, LevelSource, LevelSpawnPart, LevelStartPart, LevelSurfacesPart,
  LevelTexturesPart, LevelWeatherPart, OpenedLevel, SelectedLevel,
};
use xrf_renderer_contract::{LevelPart, RenderSceneFrame, RenderSceneId, RenderViewportId, RenderWorld};
use xrf_streaming::LoadWorkers;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRevision, XrayRoots, XraySearch, XrayTransaction};
use xrf_world::WorldLevelSource;

use crate::level::SelectedLevels;
use crate::render::{LevelSceneSubscriber, ShownLevels};
use crate::tests::fixtures::{ChangeLog, Silence, create_application, list_ready_scenes, silent_server};

const WAIT: Duration = Duration::from_secs(10);

const LEVEL: &str = "levels\\l01";

fn chunk(id: u32, payload: &[u8]) -> Vec<u8> {
  let mut bytes: Vec<u8> = id.to_le_bytes().to_vec();

  bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
  bytes.extend_from_slice(payload);

  bytes
}

const TEXTURE: &str = "textures\\prop\\prop_fence.dds";

const SHADER_SCRIPT: &str = "shaders\\r3\\def_shaders_def_vertex.s";

fn level_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = chunk(LevelHeaderChunk::CHUNK_ID, &[14, 0, 1, 0]);
  let mut shaders: Vec<u8> = 1u32.to_le_bytes().to_vec();

  shaders.extend_from_slice(b"def_shaders\\def_vertex/prop\\prop_fence\0");
  bytes.extend(chunk(LevelShadersChunk::CHUNK_ID, &shaders));
  bytes.extend(chunk(LevelVisualsChunk::CHUNK_ID, &[]));

  bytes
}

fn geometry_bytes() -> Vec<u8> {
  let mut bytes: Vec<u8> = chunk(LevelGeomFile::VERTEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes());

  bytes.extend(chunk(LevelGeomFile::INDEX_BUFFERS_CHUNK_ID, &0u32.to_le_bytes()));

  bytes
}

fn level_tree(name: &str) -> (AssetMountState, XrayRoots, XraySearch) {
  let root: PathBuf = GeneratedResources::path(&format!("level_follow/{name}"));
  let level: PathBuf = root.join("levels").join("l01");

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(&level).expect("level directory created");
  xrf_fs::write(level.join("level"), level_bytes()).expect("level written");
  xrf_fs::write(level.join("level.geom"), geometry_bytes()).expect("geometry written");

  let assets: AssetMountState = AssetMountState::new();
  let roots: XrayRoots = XrayRoots::one(root, XrayMountMode::Directory);
  let search: XraySearch = assets.search(&roots).expect("the tree mounts");

  (assets, roots, search)
}

fn new_levels(assets: &AssetMountState, pool: Option<Arc<ThreadPool>>) -> SelectedLevels {
  let levels: SelectedLevels = SelectedLevels::new("level", &SessionScopes::default());
  let levels: SelectedLevels = match pool {
    Some(pool) => levels.with_deferred_derivation(assets, pool, |current, assets| {
      OpenedLevel::derive(current, assets.get_host()).map_err(|error| error.to_string())
    }),
    None => levels.with_derivation(assets, |current, assets| {
      OpenedLevel::derive(current, assets.get_host()).map_err(|error| error.to_string())
    }),
  };

  levels.with_view_parts(LevelRenderParts::VIEW_PARTS)
}

fn open(levels: &SelectedLevels, assets: &AssetMountState, roots: &XrayRoots) -> Arc<SessionSnapshot<SelectedLevel>> {
  let id: SessionId = SessionId::generate();
  let (opened, revision): (SessionDerived<SelectedLevel>, XrayRevision) = read_level(assets, roots);

  levels
    .begin_fixture_open(id)
    .unwrap()
    .commit_fixture(opened, revision)
    .unwrap()
}

fn take_change(log: &ChangeLog) -> SessionChange {
  assert!(wait_until(|| !log.list().is_empty()), "the level moved");

  let mut changes: Vec<SessionChange> = log.drain();

  assert_eq!(changes.len(), 1, "{changes:?}");

  changes.remove(0)
}

fn read_level(assets: &AssetMountState, roots: &XrayRoots) -> (SessionDerived<SelectedLevel>, XrayRevision) {
  let source: LevelSource = LevelSource::Asset {
    logical_path: String::from(LEVEL),
  };
  let search: XraySearch = assets.search(roots).expect("the tree mounts");
  let revision: XrayRevision = search.get_vfs().get_revision();
  let opened: SessionDerived<SelectedLevel> =
    OpenedLevel::read(search, source, roots.clone(), DltxDialect::select(false), |_, _| {
      XrayEngineResolution::named(XrayEngine::Vanilla)
    })
    .expect("the level reads");

  (opened, revision)
}

fn write(assets: &AssetMountState, search: &XraySearch, path: &str, bytes: impl Into<Vec<u8>>) {
  assets
    .commit(&XrayTransaction::new(search).with_write(path, bytes).unwrap())
    .expect("the write commits");
}

fn test_pool() -> Arc<ThreadPool> {
  Arc::new(create_test_pool(2))
}

fn wait_until(mut is_done: impl FnMut() -> bool) -> bool {
  let started: Instant = Instant::now();

  while !is_done() {
    if started.elapsed() > WAIT {
      return false;
    }

    std::thread::sleep(Duration::from_millis(5));
  }

  true
}

/// Waits until the world has read the whole shown level and every part behind it is built, because a commit also marks
/// a part still being built as stale.
fn settle(world: &WorldState, snapshot: &SessionSnapshot<SelectedLevel>) {
  let is_settled = || {
    let frames: HashMap<RenderSceneId, RenderSceneFrame> = world.lock().advance_scenes(Instant::now(), HashMap::new());
    let is_streamed: bool = !frames.is_empty()
      && frames
        .values()
        .all(|frame| frame.streaming.done.contains_all(&LevelPart::LOADED));

    is_streamed
      && snapshot.parts.get::<LevelEnvironmentPart>().is_some()
      && snapshot.parts.get::<LevelWeatherPart>().is_some()
      && snapshot.parts.list_built().len() == snapshot.parts.list_inputs().len()
  };

  assert!(wait_until(is_settled), "the shown level's reads settled");
}

#[test]
fn a_commit_to_a_file_the_level_was_read_from_reads_it_again_and_streams_its_scene_afresh() {
  let (assets, roots, search) = level_tree("derived");
  let pool: Arc<ThreadPool> = test_pool();
  let levels: SelectedLevels = new_levels(&assets, Some(Arc::clone(&pool)));
  let world: WorldState = WorldState::new(LoadWorkers::new(Arc::clone(&pool)));
  let shown: ShownLevels = ShownLevels::new(silent_server());
  let log: ChangeLog = ChangeLog::default();
  let viewport: RenderViewportId = RenderViewportId(1);

  assets.add_subscriber(LevelSceneSubscriber {
    levels: levels.clone(),
    shown: shown.clone(),
    world: world.clone(),
  });
  assets.add_subscriber(log.clone());

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let source: Arc<LevelRenderSource> = shown.get_source(Arc::clone(&opened), &assets);
  let scene: RenderSceneId = {
    let mut world = world.lock();

    world.attach(viewport, Box::new(Silence));
    world
      .show_level(viewport, Some(source as Arc<dyn WorldLevelSource>))
      .expect("the level shown")
  };

  write(&assets, &search, &format!("{LEVEL}\\level"), level_bytes());

  assert!(
    wait_until(|| log.list().len() == 2),
    "the derivation landed: {:?}",
    log.list()
  );

  let changes: Vec<SessionChange> = log.list();
  let next: Arc<SessionSnapshot<SelectedLevel>> = levels.require(opened.session_id).expect("the level stays open");

  assert_eq!(changes[0].root, SessionRootChange::Deriving);
  assert_eq!(
    changes[0].revision, opened.revision,
    "the session waits at its own revision"
  );
  assert_eq!(changes[1].root, SessionRootChange::Derived);
  assert_eq!(changes[1].revision, next.revision);
  assert!(next.revision > opened.revision);
  assert!(!Arc::ptr_eq(&next.value, &opened.value), "the value was read again");
  assert_eq!(next.session_id, opened.session_id);

  let reopened: Option<RenderSceneId> = world.lock().get_asked_scene(viewport);

  assert!(
    reopened.is_some_and(|reopened| reopened != scene),
    "{reopened:?} after {scene:?}"
  );
  assert!(Arc::ptr_eq(
    shown
      .find_source(opened.session_id)
      .expect("the next source is drawn")
      .get_level(),
    &next
  ));
}

#[test]
fn a_commit_to_a_texture_of_a_shown_level_moves_its_scene_onto_the_next_snapshot_in_place() {
  let (assets, roots, search) = level_tree("kept");
  let pool: Arc<ThreadPool> = test_pool();
  let levels: SelectedLevels = new_levels(&assets, Some(Arc::clone(&pool)));
  let world: WorldState = WorldState::new(LoadWorkers::new(Arc::clone(&pool)));
  let shown: ShownLevels = ShownLevels::new(silent_server());
  let log: ChangeLog = ChangeLog::default();
  let viewport: RenderViewportId = RenderViewportId(1);

  assets.add_subscriber(LevelSceneSubscriber {
    levels: levels.clone(),
    shown: shown.clone(),
    world: world.clone(),
  });
  assets.add_subscriber(log.clone());

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let source: Arc<LevelRenderSource> = shown.get_source(Arc::clone(&opened), &assets);
  let scene: RenderSceneId = {
    let mut world = world.lock();

    world.attach(viewport, Box::new(Silence));
    world
      .show_level(viewport, Some(Arc::clone(&source) as Arc<dyn WorldLevelSource>))
      .expect("the level shown")
  };

  settle(&world, &opened);
  write(&assets, &search, TEXTURE, "created");

  let change: SessionChange = take_change(&log);
  let next: Arc<SessionSnapshot<SelectedLevel>> = levels.require(opened.session_id).expect("the level stays open");
  let followed: Arc<LevelRenderSource> = shown.find_source(opened.session_id).expect("the next source is drawn");

  assert_eq!(change.root, SessionRootChange::Kept);
  assert_eq!(change.stale_parts, vec![LevelTexturesPart::NAME]);
  assert!(!change.is_view_renewed);
  assert_eq!(
    world.lock().get_asked_scene(viewport),
    Some(scene),
    "the scene reloads in place"
  );
  assert!(Arc::ptr_eq(followed.get_level(), &next));
  assert!(Arc::ptr_eq(&next.value, &opened.value), "the level itself was kept");
  assert!(
    followed.shares_textures_with(&source),
    "the textures resolved go on with the scene"
  );
}

#[test]
fn a_shown_level_that_fails_to_read_again_stays_drawn_as_it_was() {
  let (assets, roots, search) = level_tree("failed");
  let levels: SelectedLevels = new_levels(&assets, None);
  let world: WorldState = WorldState::new(LoadWorkers::new(test_pool()));
  let shown: ShownLevels = ShownLevels::new(silent_server());
  let log: ChangeLog = ChangeLog::default();
  let viewport: RenderViewportId = RenderViewportId(1);

  assets.add_subscriber(LevelSceneSubscriber {
    levels: levels.clone(),
    shown: shown.clone(),
    world: world.clone(),
  });
  assets.add_subscriber(log.clone());

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let source: Arc<LevelRenderSource> = shown.get_source(Arc::clone(&opened), &assets);
  let scene: RenderSceneId = {
    let mut world = world.lock();

    world.attach(viewport, Box::new(Silence));
    world
      .show_level(viewport, Some(Arc::clone(&source) as Arc<dyn WorldLevelSource>))
      .expect("the level shown")
  };

  write(&assets, &search, &format!("{LEVEL}\\level"), "broken");

  let change: SessionChange = take_change(&log);

  assert!(matches!(change.root, SessionRootChange::Failed { .. }), "{change:?}");
  assert_eq!(world.lock().get_asked_scene(viewport), Some(scene), "the scene stays");
  assert!(
    Arc::ptr_eq(
      &shown.find_source(opened.session_id).expect("a source is drawn"),
      &source
    ),
    "the source drawn before stays drawn"
  );
}

#[test]
fn a_show_holding_a_snapshot_a_commit_moved_past_draws_the_source_the_commit_moved_on() {
  let (assets, roots, search) = level_tree("late_show");
  let pool: Arc<ThreadPool> = test_pool();
  let levels: SelectedLevels = new_levels(&assets, Some(Arc::clone(&pool)));
  let world: WorldState = WorldState::new(LoadWorkers::new(Arc::clone(&pool)));
  let shown: ShownLevels = ShownLevels::new(silent_server());
  let viewport: RenderViewportId = RenderViewportId(1);

  assets.add_subscriber(LevelSceneSubscriber {
    levels: levels.clone(),
    shown: shown.clone(),
    world: world.clone(),
  });

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let source: Arc<LevelRenderSource> = shown.get_source(Arc::clone(&opened), &assets);

  {
    let mut world = world.lock();

    world.attach(viewport, Box::new(Silence));
    world
      .show_level(viewport, Some(Arc::clone(&source) as Arc<dyn WorldLevelSource>))
      .expect("the level shown");
  }

  write(&assets, &search, TEXTURE, "created");

  let next: Arc<SessionSnapshot<SelectedLevel>> = levels.require(opened.session_id).expect("the level stays open");
  let followed: Arc<LevelRenderSource> = shown.find_source(opened.session_id).expect("the next source is drawn");
  // A show that took its snapshot before the commit and finishes after the follow.
  let late: Arc<LevelRenderSource> = shown.get_source(Arc::clone(&opened), &assets);

  assert!(
    Arc::ptr_eq(&late, &followed),
    "the late show draws what the follow drew"
  );
  assert!(Arc::ptr_eq(
    shown
      .find_source(opened.session_id)
      .expect("a source is drawn")
      .get_level(),
    &next
  ));
}

#[test]
fn every_show_of_one_snapshot_shares_one_source() {
  let (assets, roots, _) = level_tree("shared_source");
  let levels: SelectedLevels = new_levels(&assets, Some(test_pool()));
  let shown: ShownLevels = ShownLevels::new(silent_server());
  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let first: Arc<LevelRenderSource> = shown.get_source(Arc::clone(&opened), &assets);
  let second: Arc<LevelRenderSource> = shown.get_source(Arc::clone(&opened), &assets);

  assert!(Arc::ptr_eq(&first, &second));
}

#[test]
fn a_commit_to_the_geometry_of_an_open_level_renews_its_view() {
  let (assets, roots, search) = level_tree("view_parts");
  let levels: SelectedLevels = new_levels(&assets, Some(test_pool()));
  let log: ChangeLog = ChangeLog::default();

  assets.add_subscriber(log.clone());

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);

  write(&assets, &search, &format!("{LEVEL}\\level.geom"), "edited");

  let change: SessionChange = take_change(&log);

  assert_eq!(change.session_id, opened.session_id);
  assert_eq!(change.root, SessionRootChange::Kept);
  assert_eq!(change.stale_parts, vec![LevelGeometryPart::NAME]);
  assert!(change.is_view_renewed, "the sectors are packed from the geometry");
}

/// The geometry is released after packing, which must not count as a part the next commit has to renew.
#[test]
fn a_level_whose_geometry_was_let_go_of_renews_its_view_only_as_the_geometry_changes() {
  let (assets, roots, search) = level_tree("released_geometry");
  let levels: SelectedLevels = new_levels(&assets, None);
  let log: ChangeLog = ChangeLog::default();

  assets.add_subscriber(log.clone());

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let source: LevelRenderSource = LevelRenderSource::new(
    Arc::clone(&opened),
    Arc::clone(assets.get_host()),
    LevelAudio::new(silent_server()),
  );

  source.finish_packing();

  assert!(opened.parts.get::<LevelGeometryPart>().is_none());

  write(&assets, &search, TEXTURE, "created");

  let change: SessionChange = take_change(&log);

  assert_eq!(change.stale_parts, vec![LevelTexturesPart::NAME]);
  assert!(!change.is_view_renewed, "the sectors stand as they were packed");

  let current: Arc<SessionSnapshot<SelectedLevel>> = levels.require(opened.session_id).unwrap();

  assert!(
    current.parts.get::<LevelGeometryPart>().is_none(),
    "it is carried without its value"
  );
  assert!(
    LevelGeometryPart::get(&current, &assets.search(&roots).expect("the tree mounts")).is_ok(),
    "sectors packed again read it again"
  );

  LevelGeometryPart::release(&current);
  write(&assets, &search, &format!("{LEVEL}\\level.geom"), "edited");

  let change: SessionChange = take_change(&log);

  assert_eq!(change.stale_parts, vec![LevelGeometryPart::NAME]);
  assert!(change.is_view_renewed, "the sectors are packed from the geometry");
}

/// The textures are resolved from the surfaces, so a commit that moves the surfaces moves them too.
#[test]
fn a_commit_to_what_the_surfaces_read_lets_the_textures_go_with_them() {
  let (assets, roots, search) = level_tree("surface_reads");
  let levels: SelectedLevels = new_levels(&assets, None);
  let log: ChangeLog = ChangeLog::default();

  assets.add_subscriber(log.clone());

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);

  write(&assets, &search, SHADER_SCRIPT, "created");

  let change: SessionChange = take_change(&log);

  assert_eq!(change.root, SessionRootChange::Kept);
  assert_eq!(
    change.stale_parts,
    vec![LevelSurfacesPart::NAME, LevelTexturesPart::NAME]
  );
  assert!(change.is_view_renewed, "the surfaces the scene is drawn with moved");

  // Reading the textures again queries the surfaces, whose inputs join theirs.
  let current: Arc<SessionSnapshot<SelectedLevel>> = levels.require(opened.session_id).unwrap();

  LevelTexturesPart::get(&current, &assets.search(&roots).expect("the tree mounts"));
  write(&assets, &search, SHADER_SCRIPT, "edited");

  let change: SessionChange = take_change(&log);

  assert_eq!(
    change.stale_parts,
    vec![LevelSurfacesPart::NAME, LevelTexturesPart::NAME]
  );
}

/// The lights' read also queries the spawn, so the spawn is committed after the lights became stale alone.
#[test]
fn a_commit_to_a_file_only_a_part_read_names_that_part_stale() {
  let (assets, roots, search) = level_tree("render_reads");
  let levels: SelectedLevels = new_levels(&assets, None);
  let log: ChangeLog = ChangeLog::default();

  assets.add_subscriber(log.clone());

  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let source: LevelRenderSource = LevelRenderSource::new(
    Arc::clone(&opened),
    Arc::clone(assets.get_host()),
    LevelAudio::new(silent_server()),
  );

  // Each read finds nothing in the synthetic level, and records the lookup as it would a file.
  assert!(source.read_details().unwrap().is_none());
  assert!(source.read_particles().is_err());
  assert!(source.read_lights().is_ok());
  assert!(source.read_object_motion("zone.anm").is_err());
  LevelWeatherPart::record(&opened, &search, |search| {
    LevelEnvironment::read_modifiers(&opened, search)
  });

  for (path, parts, is_view_renewed) in [
    (format!("{LEVEL}\\level.details"), vec![LevelDetailsPart::NAME], false),
    (String::from("particles.xr"), vec![LevelParticlesPart::NAME], false),
    (String::from("lanims.xr"), vec![LevelLightsPart::NAME], false),
    (
      String::from("anims\\zone.anm"),
      vec![LevelObjectMotionsPart::NAME],
      false,
    ),
    (format!("{LEVEL}\\level.env_mod"), vec![LevelWeatherPart::NAME], false),
    // Each of these files feeds one part, so an edit moves that part and not the level. Only the geometry renews the
    // scene, because its sectors are packed from it.
    (format!("{LEVEL}\\level.ltx"), vec![LevelMapPart::NAME], false),
    (format!("{LEVEL}\\level.geom"), vec![LevelGeometryPart::NAME], true),
    (String::from(TEXTURE), vec![LevelTexturesPart::NAME], false),
    // The spawn also decides the level's start and the sections the lights use.
    (
      String::from("spawns\\all.spawn"),
      vec![LevelSectionsPart::NAME, LevelSpawnPart::NAME, LevelStartPart::NAME],
      false,
    ),
  ] {
    write(&assets, &search, &path, "created");

    let change: SessionChange = take_change(&log);

    assert_eq!(change.root, SessionRootChange::Kept, "{path}");
    assert_eq!(change.stale_parts, parts, "{path}");
    assert_eq!(change.is_view_renewed, is_view_renewed, "{path}");
  }

  let current: Arc<SessionSnapshot<SelectedLevel>> = levels.require(opened.session_id).unwrap();

  assert!(
    Arc::ptr_eq(&current.value, &opened.value),
    "the level itself was never read again"
  );
}

#[test]
fn closing_a_level_and_opening_it_again_keeps_one_scene() {
  let (assets, roots, _) = level_tree("reopened");
  let application: App<MockRuntime> = create_application(assets.clone());
  let world: State<'_, WorldState> = application.state();
  let levels: State<'_, SelectedLevels> = application.state();
  let viewport: RenderViewportId = RenderViewportId(1);

  world.lock().attach(viewport, Box::new(Silence));

  let show = || {
    let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
    let source: Arc<LevelRenderSource> = application
      .state::<ShownLevels>()
      .get_source(Arc::clone(&opened), &assets);
    let scene: Option<RenderSceneId> = world
      .lock()
      .show_level(viewport, Some(source as Arc<dyn WorldLevelSource>));

    (opened.session_id, scene.expect("the level shown"))
  };
  let (first, scene) = show();

  assert_eq!(list_ready_scenes(&world), [scene]);

  // The page opens the next level before it closes the one it shows.
  let (_, again) = show();

  assert_eq!(
    list_ready_scenes(&world).len(),
    2,
    "the first is kept while its session is open"
  );

  levels.close(&[first]);

  assert_eq!(list_ready_scenes(&world), [again]);
}

#[test]
fn a_level_closed_while_its_source_was_built_leaves_no_scene_behind() {
  let (assets, roots, _) = level_tree("closed_early");
  let application: App<MockRuntime> = create_application(assets.clone());
  let world: State<'_, WorldState> = application.state();
  let levels: State<'_, SelectedLevels> = application.state();
  let shows: State<'_, ViewportShows> = application.state();
  let viewport: RenderViewportId = RenderViewportId(1);

  world.lock().attach(viewport, Box::new(Silence));

  let ticket: u64 = shows.ask(viewport);
  let opened: Arc<SessionSnapshot<SelectedLevel>> = open(&levels, &assets, &roots);
  let source: Arc<LevelRenderSource> = application
    .state::<ShownLevels>()
    .get_source(Arc::clone(&opened), &assets);

  levels.close(&[opened.session_id]);

  let scene: Option<RenderSceneId> = shows.show_session(viewport, ticket, Some(source), || {
    levels.require(opened.session_id).is_ok()
  });

  assert_eq!(list_ready_scenes(&world), [scene.expect("the level shown")]);

  shows.show(viewport, shows.ask(viewport), None);

  assert!(list_ready_scenes(&world).is_empty());
}
