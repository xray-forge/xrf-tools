use std::path::PathBuf;
use std::sync::Arc;

use xray_level::LevelVisualsChunk;
use xrf_engine_target::{XrayEngine, XrayEngineResolution};
use xrf_environment::{LevelWeather, WeatherGraphs};
use xrf_job::{ExecutionRequest, JobHandle};
use xrf_level_source::fixtures::{new_catalog, new_level};
use xrf_level_source::{LevelEnvironment, LevelEnvironmentPart, LevelMapArea, LevelSource, SelectedLevel};
use xrf_ltx::LtxStandardDialect;
use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_host::RendererLibraries;
use xrf_renderer_offscreen::OffscreenRenderer;
use xrf_session::{SessionId, SessionParts, SessionSnapshot};
use xrf_streaming::LoadWorkers;
use xrf_testing::{GeneratedResources, GpuRequirement};
use xrf_vfs::{XrayInputRecord, XrayMountMode, XrayRoots, XrayVfsHost};

use crate::level::LevelMapSource;
use crate::renderer::{LevelMapDrawing, LevelMapRenderer};
use crate::request::LevelMapRequest;

/// Creates a level without geometry, of a game without weathers.
fn new_source(root: PathBuf) -> LevelMapSource {
  let selected: SelectedLevel = SelectedLevel {
    source: LevelSource::Asset {
      logical_path: String::from("levels\\fixture"),
    },
    roots: XrayRoots::one(root, XrayMountMode::Directory),
    dialect: Arc::new(LtxStandardDialect),
    engine: XrayEngineResolution::named(XrayEngine::Vanilla),
    level: new_level(&[]),
    visuals: LevelVisualsChunk { visuals: Vec::new() },
    outlines: Vec::new(),
    derived_data: None,
  };
  let mut snapshot: SessionSnapshot<SelectedLevel> = SessionSnapshot::new(SessionId::generate(), selected);

  snapshot.parts = SessionParts::new().with::<LevelEnvironmentPart>(
    Ok(Arc::new(LevelEnvironment {
      catalog: Arc::new(new_catalog()),
      weather: LevelWeather::resolve("fixture", "default", &WeatherGraphs::default()),
    })),
    XrayInputRecord::new(),
  );

  LevelMapSource::new(Arc::new(snapshot), Arc::new(XrayVfsHost::default()))
}

// The cancelled map leaves the renderer free for the next one at once.
#[test]
fn draws_a_map_after_a_cancelled_one_with_no_window() {
  let root: PathBuf = GeneratedResources::create_dir("level-map-renderer/empty-level").expect("the directory is made");
  let renderer: OffscreenRenderer = OffscreenRenderer::new(
    LoadWorkers::new(Arc::new(
      ExecutionRequest::Auto.resolve().build_pool().expect("the pool starts"),
    )),
    Arc::new(RendererLibraries::new(None)),
  );
  let mut maps: LevelMapRenderer = LevelMapRenderer::attach(
    renderer.get_queue().clone(),
    Arc::clone(renderer.get_world()),
    RenderViewportId(1),
  );
  let request: LevelMapRequest = LevelMapRequest {
    area: LevelMapArea {
      min_x: 0.0,
      min_z: 0.0,
      max_x: 64.0,
      max_z: 32.0,
    },
    bottom: -10.0,
    top: 10.0,
    long_side: 64,
    supersampling: None,
    settle_frames: 1,
    is_grassed: false,
  };
  let cancelled: JobHandle = JobHandle::inert();

  cancelled.cancel();
  assert!(
    maps
      .render(&cancelled, &new_source(root.clone()), request)
      .expect("nothing is drawn")
      .is_none()
  );

  let drawing: LevelMapDrawing = match maps.render(&JobHandle::inert(), &new_source(root), request) {
    Ok(drawing) => drawing.expect("nobody cancelled it"),
    Err(error) => return GpuRequirement::skip_without_device(format_args!("no map drawn: {error}")),
  };

  assert_eq!(drawing.map.dimensions(), (64, 32));
  assert_eq!(drawing.weather, None);
  assert!(
    drawing.map.pixels().all(|pixel| pixel[3] == 0),
    "an empty level covers nothing"
  );
}
