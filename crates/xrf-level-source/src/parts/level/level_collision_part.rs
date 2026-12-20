use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_chunk::ContentKey;
use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Tracer};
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
  fn name_entry(cform: &[u8]) -> String {
    let key: String = ContentKey::of(cform).iter().map(|byte| format!("{byte:02x}")).collect();

    format!("tracer-{}-{key}.bin", BvhTracer::HIERARCHY_REVISION)
  }

  fn parse_geometry(source: &LevelSource, cform: Vec<u8>) -> XrfResult<LevelCformGeometry> {
    LevelCformFile::read_geometry_from_bytes(cform)
      .map_err(|error| source.create_read_error(LevelCformFile::FILE_NAME, &error))
  }

  fn read(level: &SelectedLevel, search: &XraySearch) -> XrfResult<Arc<LevelCollision>> {
    let started: Instant = Instant::now();
    let source: &LevelSource = &level.source;
    let cform: Vec<u8> = source.read_file(search, LevelCformFile::FILE_NAME)?;
    let kept: Option<(&dyn LevelCacheStore, String)> =
      level.cache.as_deref().map(|cache| (cache, Self::name_entry(&cform)));
    let geometry: LevelCformGeometry = Self::parse_geometry(source, cform)?;
    let read: Duration = started.elapsed();
    let (tracer, is_restored): (BvhTracer, bool) = match kept {
      Some((cache, entry)) => Self::read_kept(source, cache, &entry, &geometry),
      None => (geometry.build_tracer(), false),
    };

    LevelReport::collision(source, tracer.get_face_count(), is_restored, read, started);

    Ok(Arc::new(LevelCollision {
      tracer: Arc::new(tracer),
      materials: geometry.get_faces().iter().map(|face| face.material).collect(),
    }))
  }

  /// The tracer over `geometry`, with its hierarchy restored from `cache`'s `entry` where kept there, and true; else
  /// built and kept there, and false. A kept hierarchy that is refused is warned of, then built and replaced.
  fn read_kept(
    source: &LevelSource,
    cache: &dyn LevelCacheStore,
    entry: &str,
    geometry: &LevelCformGeometry,
  ) -> (BvhTracer, bool) {
    match cache.read_cached(entry) {
      Some(bytes) => match geometry.restore_tracer(&bytes) {
        Ok(tracer) => return (tracer, true),
        Err(error) => LevelReport::refused_collision(source, &error),
      },
      None => LevelReport::unkept_collision(source),
    }

    let tracer: BvhTracer = geometry.build_tracer();

    cache.write_cached(entry, &tracer.save_hierarchy());

    (tracer, false)
  }
}
