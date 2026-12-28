use std::sync::Arc;

use xray_chunk::ChunkReader;
use xray_spawn::{AlifeObject, SpawnFile, SpawnLevelObjects};
use xrf_error::XrfResult;

use crate::provenance::level_scene_game_spawn::LevelSceneGameSpawn;
use crate::provenance::level_scene_source::LevelSceneSource;
use crate::scene::level_source_file::LevelSourceFile;

/// Objects of a game spawn on one level, which replace the entities of `level.spawn`, and the sidecar's record of the
/// spawn.
pub(crate) struct LevelGameSpawn {
  pub(crate) record: LevelSceneGameSpawn,
  pub(crate) objects: Vec<AlifeObject>,
}

impl LevelGameSpawn {
  /// Reads the objects of a game spawn whose game vertices are on the level named `level`.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn does not read or lacks an objects chunk or graph.
  pub(crate) fn read(file: &LevelSourceFile, level: &str) -> XrfResult<Self> {
    let LevelSceneSource { file: name, digest } = file.get_record();
    let chunks = ChunkReader::from_shared(Arc::clone(&file.bytes))?.read_children()?;
    let objects: SpawnLevelObjects = SpawnFile::read_level_objects_from_chunks(&chunks, level)?;

    Ok(Self {
      record: LevelSceneGameSpawn {
        file: name,
        digest,
        objects: objects.objects.len(),
        unread: objects.skipped.len(),
        disagreements: Vec::new(),
        update_packets: Vec::new(),
      },
      objects: objects.objects,
    })
  }

  /// Returns the hash for the scene's GUID, or `None` when the spawn has no objects on the level and so gives no
  /// entities.
  pub(crate) fn get_guid_hash(&self) -> Option<&str> {
    (!self.objects.is_empty()).then_some(self.record.digest.as_str())
  }
}
