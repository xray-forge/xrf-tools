use std::path::Path;

use xrf_chunk::ChunkReader;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_spawn::{AlifeObject, SpawnFile, SpawnLevelObjects};

use crate::level::provenance::level_scene_game_spawn::LevelSceneGameSpawn;
use crate::provenance::provenance_sidecar::ProvenanceSidecar;

/// A game spawn read for one level: what the sidecar records of it, and its objects on the level, which
/// the game step takes in place of `level.spawn`'s entities.
pub(crate) struct LevelGameSpawn {
  pub(crate) record: LevelSceneGameSpawn,
  pub(crate) objects: Vec<AlifeObject>,
}

impl LevelGameSpawn {
  /// The objects of the game spawn at `path` standing on the level `directory` is named after, by their game vertices.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn cannot be read or holds no objects chunk or graph, or the directory names no
  /// level.
  pub(crate) fn read(path: &Path, directory: &Path) -> XrfResult<Self> {
    let bytes: Vec<u8> = std::fs::read(path)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(path)), error.kind()))?;
    let sha256: String = ProvenanceSidecar::get_sha256_hex(&bytes);
    let level: &str = directory
      .file_name()
      .and_then(|name| name.to_str())
      .ok_or_else(|| XrfError::invalid(format!("{} names no level", format_path(directory))))?;
    let chunks = ChunkReader::from_vec(bytes)?.read_children()?;
    let objects: SpawnLevelObjects = SpawnFile::read_level_objects_from_chunks(&chunks, level)?;

    Ok(Self {
      record: LevelSceneGameSpawn {
        file: format_path(path).to_string(),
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
