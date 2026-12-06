use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_error::{XrfError, XrfResult};
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_spawn::{AlifeObject, SpawnFile, SpawnLevelObjects};
use xrf_vfs::{XrayInputRecord, XrayLogicalPath, XraySearch};

use crate::level::{LevelConfigs, LevelSource, SelectedLevel};
use crate::parts::LevelSpawn;
use crate::report::LevelReport;
use crate::spawn::LevelSpawnRelease;

/// Change event name of the spawn part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_SPAWN_PART: &str = "spawn";

/// Level's share of the game-wide spawn.
pub struct LevelSpawnPart;

impl SessionPart for LevelSpawnPart {
  type Value = XrfResult<Arc<LevelSpawn>>;

  const NAME: &'static str = LEVEL_SPAWN_PART;
}

impl LevelSpawnPart {
  /// Spawn directory (`$game_spawn$`).
  const SPAWNS_DIRECTORY: &'static str = "spawns";

  /// Game-wide spawn file.
  const SPAWN_FILE: &'static str = "all.spawn";

  /// Returns the open level's spawned objects, read at open and kept.
  ///
  /// # Errors
  ///
  /// Returns an error, repeated on later requests, when the spawn cannot be read or the level has no name.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelSpawn>> {
    current.parts.get_or_record::<Self>(search, |search| {
      Self::read(&current.source, search, &LevelConfigs::of(current))
    })
  }

  /// Returns `parts` with the spawn read at open from `inputs`.
  pub(crate) fn with(parts: SessionParts, spawn: XrfResult<Arc<LevelSpawn>>, inputs: XrayInputRecord) -> SessionParts {
    parts.with::<Self>(spawn, inputs)
  }

  /// Reads a level's spawned objects by its name, with new game releases read through `configs`.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn cannot be read or the level has no name.
  pub(crate) fn read(source: &LevelSource, search: &XraySearch, configs: &LevelConfigs) -> XrfResult<Arc<LevelSpawn>> {
    Self::read_level(search, configs, &source.require_name()?).map(Arc::new)
  }

  /// Reads the spawn's root chunks and the path it was read by.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn cannot be named or read.
  pub(crate) fn read_chunks(
    search: &XraySearch,
  ) -> XrfResult<(XrayLogicalPath, Vec<ChunkReader<InMemoryChunkDataSource>>)> {
    let path: XrayLogicalPath = XrayLogicalPath::new(Self::SPAWNS_DIRECTORY)
      .and_then(|directory| directory.join(Self::SPAWN_FILE))
      .map_err(|error| XrfError::new_invalid_error(format!("Failed to name '{}': {error}", Self::SPAWN_FILE)))?;
    let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = search
      .read(path.as_str())
      .and_then(ChunkReader::from_vec)
      .and_then(|mut it| it.read_children())
      .map_err(|error| XrfError::new_invalid_error(format!("Failed to read '{path}': {error}")))?;

    Ok((path, chunks))
  }

  /// Reads the objects on `level` at a new game, by game vertex level, reading only the objects chunk and graph header.
  fn read_level(search: &XraySearch, configs: &LevelConfigs, level: &str) -> XrfResult<LevelSpawn> {
    let started: Instant = Instant::now();
    let (path, chunks): (XrayLogicalPath, Vec<ChunkReader<InMemoryChunkDataSource>>) = Self::read_chunks(search)?;
    let read: SpawnLevelObjects = SpawnFile::read_level_objects_from_chunks(&chunks, level)
      .map_err(|error| XrfError::new_invalid_error(format!("Failed to read '{path}': {error}")))?;

    LevelReport::spawn(level, path.as_str(), &read, started);

    let released: HashMap<String, LevelSpawnRelease> = match configs.open(search) {
      Ok(project) => LevelSpawnRelease::read_new_game(&project),
      Err(error) => {
        LevelReport::unreadable_releases(LevelConfigs::DIRECTORY, &error);

        HashMap::new()
      }
    };
    let objects: Vec<AlifeObject> = read.objects;
    let releases: HashMap<usize, LevelSpawnRelease> = objects
      .iter()
      .enumerate()
      .filter_map(|(index, object)| LevelSpawnRelease::find(&released, object).map(|release| (index, release)))
      .collect();

    LevelReport::new_game_releases(level, releases.len());

    Ok(LevelSpawn {
      arrivals: read.arrivals,
      objects,
      releases,
    })
  }
}
