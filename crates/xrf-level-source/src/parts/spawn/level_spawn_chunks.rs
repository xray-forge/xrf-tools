use xray_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayLogicalPath, XraySearch};

/// Root chunks of the game-wide spawn, and the path they were read from.
pub(crate) struct LevelSpawnChunks {
  pub path: XrayLogicalPath,
  pub chunks: Vec<ChunkReader<InMemoryChunkDataSource>>,
}

impl LevelSpawnChunks {
  /// Spawn directory (`$game_spawn$`).
  const DIRECTORY: &'static str = "spawns";

  /// Game-wide spawn file.
  const FILE: &'static str = "all.spawn";

  /// Reads the spawn's root chunks.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn cannot be named or read.
  pub(crate) fn read(search: &XraySearch) -> XrfResult<Self> {
    let path: XrayLogicalPath = XrayLogicalPath::new(Self::DIRECTORY)
      .and_then(|directory| directory.join(Self::FILE))
      .map_err(|error| XrfError::invalid(format!("Failed to name '{}': {error}", Self::FILE)))?;
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = search
      .read(path.as_str())
      .and_then(ChunkReader::from_vec)
      .and_then(|mut it| it.read_children())
      .map_err(|error| XrfError::invalid(format!("Failed to read '{path}': {error}")))?;

    Ok(Self { path, chunks })
  }
}
