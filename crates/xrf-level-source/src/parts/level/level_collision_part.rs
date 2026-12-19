use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Tracer};
use xrf_level::{LevelCformFile, LevelCformGeometry};
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::{LevelSource, SelectedLevel};
use crate::report::LevelReport;

/// Change event name of the collision part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_COLLISION_PART: &str = "collision";

/// Level collision form for ray tracing, shared by object lighting, particle collision and the acoustics. It must stay
/// pooled, since its tracer sorts triangles over Rayon.
pub struct LevelCollisionPart;

impl SessionPart for LevelCollisionPart {
  type Value = XrfResult<Arc<BvhTracer>>;

  const NAME: &'static str = LEVEL_COLLISION_PART;
}

impl LevelCollisionPart {
  /// Returns the open level's collision tracer, built on first request and kept.
  ///
  /// # Errors
  ///
  /// Returns the collision form read error, repeated on later requests.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<BvhTracer>> {
    current
      .parts
      .get_or_record::<Self>(search, |search| Self::read(&current.source, search))
  }

  /// Reads the level's collision form with each triangle's material, for grass planting.
  ///
  /// # Errors
  ///
  /// Returns an error when the collision form cannot be read.
  pub fn read_geometry(source: &LevelSource, search: &XraySearch) -> XrfResult<LevelCformGeometry> {
    LevelCformFile::read_geometry_from_bytes(source.read_file(search, LevelCformFile::FILE_NAME)?)
      .map_err(|error| source.create_read_error(LevelCformFile::FILE_NAME, &error))
  }

  fn read(source: &LevelSource, search: &XraySearch) -> XrfResult<Arc<BvhTracer>> {
    let started: Instant = Instant::now();
    let geometry: LevelCformGeometry = Self::read_geometry(source, search)?;
    let read: Duration = started.elapsed();
    let tracer: BvhTracer = geometry.build_tracer();

    LevelReport::collision(source, tracer.get_face_count(), read, started);

    Ok(Arc::new(tracer))
  }
}
