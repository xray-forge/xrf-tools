use std::sync::Arc;
use std::time::Instant;

use xray_level::LevelCformGeometry;
use xrf_cache::DerivedData;
use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Tracer};
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::{LevelSource, SelectedLevel};
use crate::parts::level::derived_tracer::DerivedTracer;
use crate::parts::{LevelCollision, LevelCollisionForm, LevelCollisionFormPart};
use crate::report::LevelReport;

/// Change event name of the collision part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_COLLISION_PART: &str = "collision";

/// Collision tracer of a level and each face's material, derived from its collision form.
///
/// It must stay pooled, since building the tracer sorts triangles over Rayon.
pub struct LevelCollisionPart;

impl SessionPart for LevelCollisionPart {
  type Value = XrfResult<Arc<LevelCollision>>;

  const NAME: &'static str = LEVEL_COLLISION_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelCollisionFormPart>()];
}

impl LevelCollisionPart {
  /// Returns the open level's collision, read on first request and kept.
  ///
  /// With a derived data cache, the tracer's hierarchy is restored from it, or built and stored there for the next
  /// open.
  ///
  /// # Errors
  ///
  /// Returns the collision form read error, repeated on later requests.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelCollision>> {
    current
      .parts
      .get_or_record::<Self>(search, |search| Self::read(current, search))
  }

  fn read(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelCollision>> {
    let source: &LevelSource = &current.source;
    let form: Arc<LevelCollisionForm> = LevelCollisionFormPart::get(current, search)?;
    let geometry: &LevelCformGeometry = &form.geometry;
    let started: Instant = Instant::now();
    let tracer: BvhTracer = DerivedTracer { source, form: &form }.read(current.derived_data.as_deref())?;

    LevelReport::collision(source, tracer.get_face_count(), started);

    Ok(Arc::new(LevelCollision {
      tracer: Arc::new(tracer),
      materials: geometry.get_faces().iter().map(|face| face.material).collect(),
    }))
  }
}
