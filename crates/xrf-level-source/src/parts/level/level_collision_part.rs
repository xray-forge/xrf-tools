use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_cache::AppCacheStore;
use xrf_chunk::ContentKey;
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
/// pooled, since its tracer sorts triangles over Rayon when it is built rather than restored.
pub struct LevelCollisionPart;

impl SessionPart for LevelCollisionPart {
  type Value = XrfResult<Arc<BvhTracer>>;

  const NAME: &'static str = LEVEL_COLLISION_PART;
}

impl LevelCollisionPart {
  /// Returns the open level's collision tracer, built on first request and kept; with the level's cache, its hierarchy
  /// is restored from there, or built and kept there for the next open.
  ///
  /// # Errors
  ///
  /// Returns the collision form read error, repeated on later requests.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<BvhTracer>> {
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

  fn read(level: &SelectedLevel, search: &XraySearch) -> XrfResult<Arc<BvhTracer>> {
    let started: Instant = Instant::now();
    let source: &LevelSource = &level.source;
    let cform: Vec<u8> = source.read_file(search, LevelCformFile::FILE_NAME)?;
    let kept: Option<(&AppCacheStore, String)> = level.cache.as_ref().map(|cache| (cache, Self::name_entry(&cform)));
    let geometry: LevelCformGeometry = Self::parse_geometry(source, cform)?;
    let read: Duration = started.elapsed();
    let (tracer, is_restored): (BvhTracer, bool) = match kept {
      Some((cache, entry)) => Self::read_kept(source, cache, &entry, &geometry),
      None => (geometry.build_tracer(), false),
    };

    LevelReport::collision(source, tracer.get_face_count(), is_restored, read, started);

    Ok(Arc::new(tracer))
  }

  /// The tracer over `geometry`, with its hierarchy restored from `cache`'s `entry` where kept there, and true; else
  /// built and kept there, and false. A kept hierarchy that is refused is warned of, then built and replaced.
  fn read_kept(
    source: &LevelSource,
    cache: &AppCacheStore,
    entry: &str,
    geometry: &LevelCformGeometry,
  ) -> (BvhTracer, bool) {
    match cache.read(entry) {
      Some(bytes) => match BvhTracer::restore_hierarchy(geometry.get_triangles(), &bytes) {
        Ok(tracer) => return (tracer, true),
        Err(error) => LevelReport::refused_collision(source, &error),
      },
      None => LevelReport::unkept_collision(source, cache.get_name()),
    }

    let tracer: BvhTracer = geometry.build_tracer();

    if let Err(error) = cache.write(entry, &tracer.save_hierarchy()) {
      LevelReport::unwritten_collision(source, &error);
    }

    (tracer, false)
  }
}
