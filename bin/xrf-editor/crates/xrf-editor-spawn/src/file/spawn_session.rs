use std::path::PathBuf;

use xray_spawn::SpawnFile;
use xrf_editor_core::TauriResult;

use crate::file::{SpawnChunk, SpawnChunkKind, SpawnSessionDescriptor};

/// Opened spawn: the parsed file and its description.
pub struct SpawnSession {
  pub descriptor: SpawnSessionDescriptor,
  pub file: SpawnFile,
}

impl SpawnSession {
  /// Creates the session of `file`, read from `path`.
  pub fn new(path: PathBuf, file: SpawnFile) -> Self {
    Self {
      descriptor: SpawnSessionDescriptor {
        path,
        header: file.header.clone(),
      },
      file,
    }
  }

  /// Reads the packed spawn at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the path when the file cannot be read as a spawn.
  pub fn read(path: PathBuf) -> TauriResult<Self> {
    let file: SpawnFile =
      SpawnFile::read_from_path(&path).map_err(|error| format!("Cannot open spawn '{}': {error}", path.display()))?;

    Ok(Self::new(path, file))
  }

  /// Returns the description of the spawn, without its large chunks.
  pub fn describe(&self) -> SpawnSessionDescriptor {
    self.descriptor.clone()
  }

  /// Returns a copy of one large chunk.
  pub fn read_chunk(&self, kind: SpawnChunkKind) -> SpawnChunk {
    match kind {
      SpawnChunkKind::AlifeSpawn => SpawnChunk::AlifeSpawn(self.file.alife_spawn.clone()),
      SpawnChunkKind::ArtefactSpawn => SpawnChunk::ArtefactSpawn(self.file.artefact_spawn.clone()),
      SpawnChunkKind::Patrols => SpawnChunk::Patrols(self.file.patrols.clone()),
      SpawnChunkKind::Graphs => SpawnChunk::Graphs(self.file.graphs.clone()),
    }
  }
}
