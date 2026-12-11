use std::sync::Arc;

use xrf_chunk::ChunkReader;
use xrf_error::XrfResult;
use xrf_spawn::{AlifeObject, SpawnFile, SpawnLevelObjects};

use crate::provenance::level_scene_game_spawn::LevelSceneGameSpawn;
use crate::provenance::level_scene_source::LevelSceneSource;
use crate::scene::level_source_file::LevelSourceFile;

/// A game spawn read for one level: what the sidecar records of it, and its objects on the level, which
/// the game step takes in place of `level.spawn`'s entities.
pub(crate) struct LevelGameSpawn {
  pub(crate) record: LevelSceneGameSpawn,
  pub(crate) objects: Vec<AlifeObject>,
}

impl LevelGameSpawn {
  /// The objects of the game spawn `file` standing on the level named `level`, by their game vertices.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn cannot be read or holds no objects chunk or graph.
  pub(crate) fn read(file: &LevelSourceFile, level: &str) -> XrfResult<Self> {
    let LevelSceneSource { file: name, sha256 } = file.get_record();
    let chunks = ChunkReader::from_shared(Arc::clone(&file.bytes))?.read_children()?;
    let objects: SpawnLevelObjects = SpawnFile::read_level_objects_from_chunks(&chunks, level)?;

    Ok(Self {
      record: LevelSceneGameSpawn {
        file: name,
        sha256,
        objects: objects.objects.len(),
        unread: objects.skipped.len(),
        disagreements: Vec::new(),
        update_packets: Vec::new(),
      },
      objects: objects.objects,
    })
  }

  /// The hash the scene's GUID takes of it, where it holds objects on the level: only then do the entities come from
  /// it.
  pub(crate) fn get_guid_hash(&self) -> Option<&str> {
    (!self.objects.is_empty()).then_some(self.record.sha256.as_str())
  }
}
