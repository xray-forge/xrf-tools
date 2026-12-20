use std::sync::Arc;
use std::time::Instant;

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_geometry::BvhTracer;
use xrf_level::{LevelLight, LevelLightsChunk, LevelLightsFile};
use xrf_level_source::{LevelCollisionPart, LevelSource, LevelSpawn, LevelSpawnPart, SelectedLevel};
use xrf_math::{Sphere, Vector3d};
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;
use xrf_visual::{HemiEstimator, VisualTransform};

use crate::parts::{LevelSpawnObjectHemi, NamedSpawnVisual};
use crate::report::LevelPresentationReport;
use crate::spawn::LevelSpawnCategory;

/// Change event name of the hemisphere lighting part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_HEMI_PART: &str = "hemi";

/// Spawned object and camera lighting: `CROS_impl`'s estimate over the collision form and compiled lights.
pub struct LevelHemiPart;

impl SessionPart for LevelHemiPart {
  type Value = XrfResult<Arc<HemiEstimator>>;

  const NAME: &'static str = LEVEL_HEMI_PART;
}

impl LevelHemiPart {
  /// Compiled lights whose point lights light dynamic objects (`CLight_DB::LoadHemi`).
  pub(crate) const LIGHTS_FILE: &'static str = "build.lights";

  /// Returns the open level's estimator, built on first request and kept.
  ///
  /// # Errors
  ///
  /// Returns the collision form read error, repeated on later requests.
  pub(crate) fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<HemiEstimator>> {
    current.parts.get_or_record::<Self>(search, |search| {
      Self::read(current, search).inspect_err(|error| LevelPresentationReport::missing_hemi(&current.source, error))
    })
  }

  /// Estimates the renderer-space light cube of every drawn spawned object standing as one of `spheres`' visuals.
  ///
  /// It runs on its caller's thread alone: a loader's batch of a few visuals estimates in about a millisecond, and
  /// split across the pool from inside that loader's job, the thread waiting for its parts took up other queued loads
  /// and returned after them, 220 to 310 times as long, so the last batches ended a level's objects late.
  pub(crate) fn estimate_spawn(
    estimator: &HemiEstimator,
    spawn: &LevelSpawn,
    spheres: &HashMap<&str, &Sphere>,
  ) -> Vec<LevelSpawnObjectHemi> {
    spawn
      .objects
      .iter()
      .enumerate()
      .filter_map(|(index, object)| {
        let (_, visual) = LevelSpawnCategory::get_drawn_visual(object)?;
        let sphere: &Sphere = spheres.get(visual)?;
        // The visual's sphere is in renderer space, and so is where the object stands it; the form is the engine's.
        let centre: Vector3d =
          VisualTransform::of_spawn(&object.header.position, &object.header.direction).apply_to_point(&sphere.center);
        let estimate = estimator.estimate(&Vector3d::new(centre.x, centre.y, -centre.z), sphere.radius);

        Some(LevelSpawnObjectHemi {
          cube: estimate.cube.to_renderer_space().faces,
          sky: estimate.sky,
          index: index as u32,
        })
      })
      .collect()
  }

  /// Estimates the lighting of each object standing as a read visual; empty when the spawn is unreadable.
  pub(crate) fn estimate_visuals(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
    estimator: &HemiEstimator,
    read: &[NamedSpawnVisual<'_>],
  ) -> Vec<LevelSpawnObjectHemi> {
    let Ok(spawn) = LevelSpawnPart::get(current, search) else {
      return Vec::new();
    };
    let spheres: HashMap<&str, &Sphere> = read
      .iter()
      .map(|NamedSpawnVisual { name, visual }| (*name, &visual.package.description.declared_bounds.bounding_sphere))
      .collect();

    Self::estimate_spawn(estimator, &spawn, &spheres)
  }

  fn read(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<HemiEstimator>> {
    let started: Instant = Instant::now();
    let tracer: Arc<BvhTracer> = Arc::clone(&LevelCollisionPart::get(current, search)?.tracer);
    let estimator: HemiEstimator = HemiEstimator::new(tracer, &Self::read_lights(&current.source, search));

    LevelPresentationReport::hemi(&current.source, estimator.get_light_count(), started);

    Ok(Arc::new(estimator))
  }

  /// Reads the compiled lights `CLight_DB::LoadHemi` uses; empty when `build.lights` is missing or unreadable.
  fn read_lights(source: &LevelSource, search: &XraySearch) -> Vec<LevelLight> {
    let file: XrfResult<Option<LevelLightsFile>> = source
      .read_optional_file(search, Self::LIGHTS_FILE)
      .and_then(|bytes| bytes.map(LevelLightsFile::read_from_bytes).transpose());

    match file {
      Ok(file) => file
        .iter()
        .flat_map(|file| &file.chunks)
        .filter(|chunk| chunk.get_id() == LevelLightsChunk::HEMI_CHUNK_ID)
        .flat_map(LevelLightsChunk::get_lights)
        .cloned()
        .collect(),
      Err(error) => {
        LevelPresentationReport::unreadable_lights(source, &error);

        Vec::new()
      }
    }
  }
}
