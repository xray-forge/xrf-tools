use std::sync::Arc;
use std::time::Instant;

use xray_level::{LevelLight, LevelLightsChunk, LevelLightsFile};
use xrf_error::XrfResult;
use xrf_geometry::BvhTracer;
use xrf_level_source::{LevelCollisionPart, LevelSource, SelectedLevel};
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;
use xrf_visual::HemiEstimator;

use crate::report::LevelPresentationReport;

/// Change event name of the hemisphere lighting part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_HEMI_PART: &str = "hemi";

/// Session part holding the hemi estimator of spawned objects and the camera (`CROS_impl`), built over the collision
/// form and compiled lights.
pub struct LevelHemiPart;

impl SessionPart for LevelHemiPart {
  type Value = XrfResult<Arc<HemiEstimator>>;

  const NAME: &'static str = LEVEL_HEMI_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelCollisionPart>()];
}

impl LevelHemiPart {
  /// File of the compiled lights that light dynamic objects (`CLight_DB::LoadHemi`).
  pub(crate) const LIGHTS_FILE: &'static str = "build.lights";

  /// Returns the open level's estimator, built on first request and kept.
  ///
  /// # Errors
  ///
  /// Returns an error when the collision form cannot be read; the error is kept and returned again on later requests.
  pub(crate) fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<HemiEstimator>> {
    current.parts.get_or_record::<Self>(search, |search| {
      Self::read(current, search).inspect_err(|error| LevelPresentationReport::missing_hemi(&current.source, error))
    })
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
