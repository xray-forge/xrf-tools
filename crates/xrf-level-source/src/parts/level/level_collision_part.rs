use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Tracer};
use xrf_hash::{ContentKey, DigestHex};
use xrf_level::{LevelCformFile, LevelCformGeometry};
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::{LevelCacheStore, LevelSource, SelectedLevel};
use crate::parts::LevelCollision;
use crate::report::LevelReport;

/// Change event name of the collision part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_COLLISION_PART: &str = "collision";

/// Level collision form for ray tracing and each face's material, shared by object lighting, particle collision and the
/// acoustics. It must stay pooled, since its tracer sorts triangles over Rayon when it is built rather than restored.
pub struct LevelCollisionPart;

impl SessionPart for LevelCollisionPart {
  type Value = XrfResult<Arc<LevelCollision>>;

  const NAME: &'static str = LEVEL_COLLISION_PART;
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

  /// Reads the level's collision form with each triangle's material, for grass planting.
  ///
  /// # Errors
  ///
  /// Returns an error when the collision form cannot be read.
  pub fn read_geometry(source: &LevelSource, search: &XraySearch) -> XrfResult<LevelCformGeometry> {
    Self::parse_geometry(source, source.read_file(search, LevelCformFile::FILE_NAME)?)
  }

  /// What names the tracer of the form `cform`, a `level.cform`'s bytes, in a level's cache: the hierarchy's revision,
  /// which a change to how the form's faces are read raises too, and the form's key.
  fn format_cache_entry(cform: &[u8]) -> String {
    format!(
      "tracer-{}-{}.bin",
      BvhTracer::HIERARCHY_REVISION,
      DigestHex(&ContentKey::of(cform))
    )
  }

  fn parse_geometry(source: &LevelSource, cform: Vec<u8>) -> XrfResult<LevelCformGeometry> {
    LevelCformFile::read_geometry_from_bytes(cform)
      .map_err(|error| source.create_read_error(LevelCformFile::FILE_NAME, &error))
  }

  fn read(level: &SelectedLevel, search: &XraySearch) -> XrfResult<Arc<LevelCollision>> {
    let started: Instant = Instant::now();
    let source: &LevelSource = &level.source;
    let cform: Vec<u8> = source.read_file(search, LevelCformFile::FILE_NAME)?;
    let entry: Option<String> = level.cache.is_some().then(|| Self::format_cache_entry(&cform));
    let geometry: LevelCformGeometry = Self::parse_geometry(source, cform)?;
    let read: Duration = started.elapsed();
    let TracerRead { tracer, is_restored } = match (level.cache.as_deref(), entry) {
      (Some(cache), Some(entry)) => Self::read_cached_tracer(source, cache, &entry, &geometry),
      _ => TracerRead {
        tracer: geometry.build_tracer(),
        is_restored: false,
      },
    };

    LevelReport::collision(source, tracer.get_face_count(), is_restored, read, started);

    Ok(Arc::new(LevelCollision {
      tracer: Arc::new(tracer),
      materials: geometry.get_faces().iter().map(|face| face.material).collect(),
    }))
  }

  /// The tracer over `geometry`, its hierarchy restored from `cache`'s `entry` on a hit; on a miss built and written
  /// there. A cached hierarchy that is rejected is warned of, then built and replaced.
  fn read_cached_tracer(
    source: &LevelSource,
    cache: &dyn LevelCacheStore,
    entry: &str,
    geometry: &LevelCformGeometry,
  ) -> TracerRead {
    match cache.read_cached(entry) {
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

    cache.write_cached(entry, &tracer.save_hierarchy());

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
