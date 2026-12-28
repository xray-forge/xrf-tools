use std::sync::Arc;
use std::time::Instant;

use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Tracer};
use xrf_level::LevelCformGeometry;
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::{LevelSource, SelectedLevel};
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
  /// Cache bucket of the tracer hierarchies.
  const CACHE_BUCKET: &'static str = "tracer";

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

  /// Returns the cache key of the tracer of a form with `key` (`LevelCollisionForm::key`), which includes the
  /// hierarchy's revision.
  fn get_cache_key(key: &[u8; 16]) -> DerivedDataKey {
    DerivedDataKey::of(Self::CACHE_BUCKET, &[&BvhTracer::HIERARCHY_REVISION.to_le_bytes(), key])
  }

  fn read(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelCollision>> {
    let source: &LevelSource = &current.source;
    let form: Arc<LevelCollisionForm> = LevelCollisionFormPart::get(current, search)?;
    let geometry: &LevelCformGeometry = &form.geometry;
    let started: Instant = Instant::now();
    let TracerRead { tracer, is_restored } = match current.derived_data.as_deref() {
      Some(cache) => Self::read_cached_tracer(source, cache, Self::get_cache_key(&form.key), geometry),
      None => TracerRead {
        tracer: geometry.build_tracer(),
        is_restored: false,
      },
    };

    LevelReport::collision(source, tracer.get_face_count(), is_restored, started);

    Ok(Arc::new(LevelCollision {
      tracer: Arc::new(tracer),
      materials: geometry.get_faces().iter().map(|face| face.material).collect(),
    }))
  }

  /// Returns the tracer over `geometry`, restored from the hierarchy `cache` holds under `key`, or built and stored
  /// there. A rejected hierarchy is logged and replaced.
  fn read_cached_tracer(
    source: &LevelSource,
    cache: &dyn DerivedDataCache,
    key: DerivedDataKey,
    geometry: &LevelCformGeometry,
  ) -> TracerRead {
    match cache.get(key) {
      Some(bytes) => match geometry.restore_tracer(&bytes) {
        Ok(tracer) => {
          return TracerRead {
            tracer,
            is_restored: true,
          };
        }
        Err(error) => {
          cache.refuse(key);
          LevelReport::collision_cache_rejected(source, &error);
        }
      },
      None => LevelReport::collision_cache_miss(source),
    }

    let tracer: BvhTracer = geometry.build_tracer();

    cache.put(key, &tracer.save_hierarchy());

    TracerRead {
      tracer,
      is_restored: false,
    }
  }
}

/// Collision tracer of a level, and whether its hierarchy came from the cache.
struct TracerRead {
  tracer: BvhTracer,
  is_restored: bool,
}
