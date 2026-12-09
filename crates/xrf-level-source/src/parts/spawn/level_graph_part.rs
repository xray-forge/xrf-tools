use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_session::{SessionPart, SessionSnapshot};
use xrf_spawn::{SpawnFile, SpawnLevelGraph};
use xrf_vfs::XraySearch;

use crate::level::SelectedLevel;
use crate::parts::LevelSpawnChunks;

/// Change event name of the graph part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_GRAPH_PART: &str = "graph";

/// Level graph points, patrols and every level's world placement, drawn by map annotations.
pub struct LevelGraphPart;

impl SessionPart for LevelGraphPart {
  type Value = XrfResult<Arc<SpawnLevelGraph>>;

  const NAME: &'static str = LEVEL_GRAPH_PART;
}

impl LevelGraphPart {
  /// Returns the open level's graph points, patrols and level placements, read from the spawn on first draw and kept.
  ///
  /// # Errors
  ///
  /// Returns an error, repeated on later requests, when the graph or patrols cannot be read or the level has no name.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<SpawnLevelGraph>> {
    current.parts.get_or_record::<Self>(search, |search| {
      let level: String = current.source.require_name()?;
      let LevelSpawnChunks { path, chunks } = LevelSpawnChunks::read(search)?;

      SpawnFile::read_level_graph_from_chunks(&chunks, &level)
        .map(Arc::new)
        .map_err(|error| XrfError::invalid(format!("Failed to read the graph of '{path}': {error}")))
    })
  }
}
