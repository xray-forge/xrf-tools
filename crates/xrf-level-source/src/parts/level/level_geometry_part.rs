use std::sync::Arc;

use xrf_chunk::InMemoryChunkDataSource;
use xrf_error::XrfResult;
use xrf_level::{LevelGeomFile, LevelGeomSource};
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::{LevelSource, SelectedLevel};

/// Change event name of the render geometry part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_GEOMETRY_PART: &str = "geometry";

/// Render geometry sectors are packed from: `level.geom` read whole and served by range. It is shared rather than
/// locked, so sectors pack in parallel.
pub struct LevelGeometryPart;

impl SessionPart for LevelGeometryPart {
  type Value = XrfResult<Arc<LevelGeomSource<InMemoryChunkDataSource>>>;

  const NAME: &'static str = LEVEL_GEOMETRY_PART;
}

impl LevelGeometryPart {
  /// Returns `parts` with `geometry` kept as the geometry part, read from `inputs` at open.
  pub(crate) fn with(
    parts: SessionParts,
    geometry: Arc<LevelGeomSource<InMemoryChunkDataSource>>,
    inputs: XrayInputRecord,
  ) -> SessionParts {
    parts.with::<Self>(Ok(geometry), inputs)
  }

  /// Returns the open level's render geometry, read on first request and kept.
  ///
  /// # Errors
  ///
  /// Returns the `level.geom` read error, repeated on later requests.
  pub fn get(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
  ) -> XrfResult<Arc<LevelGeomSource<InMemoryChunkDataSource>>> {
    current
      .parts
      .get_or_record::<Self>(search, |search| Self::read(&current.source, search).map(Arc::new))
  }

  /// Drops the open level's render geometry, read again on the next request. Later snapshots still carry the part, and
  /// it goes stale with `level.geom`.
  pub fn release(current: &SessionSnapshot<SelectedLevel>) {
    current.parts.release::<Self>();
  }

  /// Reads a level's render geometry, keeping payloads in memory. On the calling thread alone, since [`Self::get`] reads
  /// it inside the part's lock.
  ///
  /// # Errors
  ///
  /// Returns an error when `level.geom` cannot be read.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch) -> XrfResult<LevelGeomSource<InMemoryChunkDataSource>> {
    Self::parse(source, source.read_file(search, LevelGeomFile::FILE_NAME)?)
  }

  /// Reads a level's render geometry as [`Self::read`] does, decoding `level.geom` on every worker of the pool the call
  /// runs on, for an open holding no lock ([`LevelSource::read_file_parallel`]).
  ///
  /// # Errors
  ///
  /// Returns an error when `level.geom` cannot be read.
  pub(crate) fn read_parallel(
    source: &LevelSource,
    search: &XraySearch,
  ) -> XrfResult<LevelGeomSource<InMemoryChunkDataSource>> {
    Self::parse(source, source.read_file_parallel(search, LevelGeomFile::FILE_NAME)?)
  }

  fn parse(source: &LevelSource, bytes: Vec<u8>) -> XrfResult<LevelGeomSource<InMemoryChunkDataSource>> {
    LevelGeomSource::open_from_bytes(bytes).map_err(|error| source.create_read_error(LevelGeomFile::FILE_NAME, &error))
  }
}
