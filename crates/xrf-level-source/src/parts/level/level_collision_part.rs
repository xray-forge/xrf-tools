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

/// The level's collision tracer and each face's material, derived from its collision form and shared by object
/// lighting, particle collision and the acoustics. It must stay pooled, since its tracer sorts triangles over Rayon
/// when it is built rather than restored.
pub struct LevelCollisionPart;

impl SessionPart for LevelCollisionPart {
  type Value = XrfResult<Arc<LevelCollision>>;

  const NAME: &'static str = LEVEL_COLLISION_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelCollisionFormPart>()];
}

impl LevelCollisionPart {
  /// Returns the open level's collision, its tracer built on first request and kept; with the level's cache, the
  /// tracer's hierarchy is restored from there, or built and kept there for the next open.
  ///
  /// # Errors
  ///
  /// Returns the collision form read error, repeated on later requests.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelCollision>> {
    current
      .parts
      .get_or_record::<Self>(search, |search| Self::read(current, search))
  }

  /// The bucket a level's tracer hierarchies are kept in.
  const CACHE_BUCKET: &'static str = "tracer";

  /// What names the tracer of a form keyed `key` (`LevelCollisionForm::key`) in the derived data cache: the hierarchy's
  /// revision and the form's key, which a change to how the form is read changes too.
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

  /// The tracer over `geometry`, its hierarchy restored from what `cache` keeps under `key` on a hit; on a miss built
  /// and kept there. A cached hierarchy that is rejected is warned of, then built and replaced.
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
        Err(error) => LevelReport::collision_cache_rejected(source, &error),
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

/// A level's collision tracer, and whether its hierarchy came from the cache rather than being built.
struct TracerRead {
  tracer: BvhTracer,
  is_restored: bool,
}
