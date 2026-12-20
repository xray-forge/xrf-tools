use std::collections::BTreeMap;
use std::rc::Rc;

use xrf_chunk::{ChunkReader, InMemoryChunkDataSource};
use xrf_editable_level::EditableLevelGuid;
use xrf_error::XrfResult;
use xrf_hash::ContentGuid;
use xrf_level::LevelFile;
use xrf_object_rawdata::ProvenanceSidecar;

use crate::provenance::level_scene_source::LevelSceneSource;
use crate::scene::level_bundle::LevelBundle;
use crate::scene::level_scene_listing::LevelSceneListing;

/// The files of a level's directory a decompile reads: each one's bytes until a step takes them, the bundle once
/// parsed, and what the sidecar records of each, hashed as it was read.
pub(crate) struct LevelSceneSources {
  /// Each file by its path in the level's directory, `/` between its directories.
  files: BTreeMap<String, Vec<u8>>,
  recorded: Vec<LevelSceneSource>,
  /// The bundle, read the first time a step asks for it, and shared with every step after; `None` inside where the
  /// directory holds none.
  bundle: Option<Option<Rc<LevelBundle>>>,
}

impl LevelSceneSources {
  /// The sources a decompile hands its steps, each of `files` hashed for the sidecar.
  pub(crate) fn new(files: BTreeMap<String, Vec<u8>>) -> Self {
    let recorded: Vec<LevelSceneSource> = files
      .iter()
      .map(|(name, bytes)| LevelSceneSource {
        file: name.clone(),
        sha256: ProvenanceSidecar::get_sha256_hex(bytes),
      })
      .collect();

    Self {
      files,
      recorded,
      bundle: None,
    }
  }

  /// The paths of the files read of `listing`'s directory and not yet handed over, in name order.
  pub(crate) fn get_listed(&self, listing: &LevelSceneListing) -> Vec<String> {
    let prefix: String = format!("{}/", listing.directory);

    self
      .files
      .keys()
      .filter(|name| name.starts_with(&prefix))
      .cloned()
      .collect()
  }

  /// The scene's GUID: the content GUID of each source's name, a zero, its length and its bytes, in the order of their
  /// names, then `extra`, the hash of a source read beside the directory, where given.
  pub(crate) fn get_guid(&self, extra: Option<&str>) -> EditableLevelGuid {
    let mut guid: ContentGuid = ContentGuid::new();

    for (name, bytes) in &self.files {
      guid.update(name.as_bytes());
      guid.update(&[0]);
      guid.update(&(bytes.len() as u64).to_le_bytes());
      guid.update(bytes);
    }

    if let Some(extra) = extra {
      guid.update(extra.as_bytes());
    }

    let digest: [u8; 16] = guid.finish();
    let half = |offset: usize| {
      let mut bytes: [u8; 8] = [0; 8];

      bytes.copy_from_slice(&digest[offset..offset + 8]);
      u64::from_le_bytes(bytes)
    };

    EditableLevelGuid {
      g0: half(0),
      g1: half(8),
    }
  }

  /// The bytes of `name`, handed over once, or none where the directory holds no such file.
  pub(crate) fn take(&mut self, name: &str) -> Option<Vec<u8>> {
    self.files.remove(name)
  }

  /// The file `name` read by `read`, handed over once, or none where the directory holds no such file.
  ///
  /// # Errors
  ///
  /// Returns an error as `read` does.
  pub(crate) fn take_read<F>(
    &mut self,
    name: &str,
    read: impl FnOnce(Vec<u8>) -> XrfResult<F>,
  ) -> XrfResult<Option<F>> {
    self.take(name).map(read).transpose()
  }

  /// The file `name` read by `read` without handing it over, for a step that needs a file another step decompiles,
  /// or none where the directory holds no such file or it was handed over already.
  ///
  /// # Errors
  ///
  /// Returns an error as `read` does.
  pub(crate) fn peek_read<F>(&self, name: &str, read: impl FnOnce(Vec<u8>) -> XrfResult<F>) -> XrfResult<Option<F>> {
    self.files.get(name).cloned().map(read).transpose()
  }

  /// The compiled bundle, read the first time it is asked for, or none where the directory holds no `level`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bundle is not one.
  pub(crate) fn get_bundle(&mut self) -> XrfResult<Option<Rc<LevelBundle>>> {
    if self.bundle.is_none() {
      let bundle: Option<Rc<LevelBundle>> = match self.take(LevelFile::FILE_NAME) {
        Some(bytes) => {
          let chunks: Vec<ChunkReader<InMemoryChunkDataSource>> = ChunkReader::from_vec(bytes)?.read_children()?;

          Some(Rc::new(LevelBundle {
            file: LevelFile::read_from_chunks(&chunks)?,
            visuals: LevelFile::read_visuals_from_chunks(&chunks)?,
          }))
        }
        None => None,
      };

      self.bundle = Some(bundle);
    }

    Ok(self.bundle.clone().flatten())
  }

  /// Whether the directory held `name`, taken or not.
  pub(crate) fn holds(&self, name: &str) -> bool {
    self.recorded.iter().any(|source| source.file == name)
  }

  /// Those of `names` the directory held, in their order.
  pub(crate) fn get_held(&self, names: &[&'static str]) -> Vec<&'static str> {
    names.iter().copied().filter(|name| self.holds(name)).collect()
  }

  /// What the sidecar records of every source read.
  pub(crate) fn get_recorded(&self) -> &[LevelSceneSource] {
    &self.recorded
  }
}
