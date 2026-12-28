use std::rc::Rc;

use xray_chunk::{ChunkReader, InMemoryChunkDataSource};
use xray_editable_level::EditableLevelGuid;
use xray_level::LevelFile;
use xray_object_rawdata::ProvenanceSidecar;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_hash::ContentGuid;

use crate::provenance::level_scene_source::LevelSceneSource;
use crate::scene::level_bundle::LevelBundle;
use crate::scene::level_scene_listing::LevelSceneListing;

/// Files of a level's directory during a decompile: the bytes no step has taken yet, the parsed bundle, and a hashed
/// record of each file for the sidecar.
pub(crate) struct LevelSceneSources {
  /// Bytes by path in the level's directory, separated by `/`.
  files: BTreeMap<String, Vec<u8>>,
  recorded: Vec<LevelSceneSource>,
  /// Bundle, read when first asked for and then shared; the inner `None` means the level has none.
  bundle: Option<Option<Rc<LevelBundle>>>,
}

impl LevelSceneSources {
  /// Creates the sources, hashing each of `files` for the sidecar.
  pub(crate) fn new(files: BTreeMap<String, Vec<u8>>) -> Self {
    let recorded: Vec<LevelSceneSource> = files
      .iter()
      .map(|(name, bytes)| LevelSceneSource {
        file: name.clone(),
        digest: ProvenanceSidecar::get_digest_hex(bytes),
      })
      .collect();

    Self {
      files,
      recorded,
      bundle: None,
    }
  }

  /// Returns the paths of `listing` not yet taken, sorted by name.
  pub(crate) fn get_listed(&self, listing: &LevelSceneListing) -> Vec<String> {
    let prefix: String = format!("{}/", listing.directory);

    self
      .files
      .keys()
      .filter(|name| name.starts_with(&prefix))
      .cloned()
      .collect()
  }

  /// Returns the scene's GUID, the content GUID of each source in name order (its name, a zero, its length and its
  /// bytes), then of `extra`, the hash of a source from outside the directory.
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

  /// Takes the bytes of `name`, or returns `None` where the level has no such file or it was taken.
  pub(crate) fn take(&mut self, name: &str) -> Option<Vec<u8>> {
    self.files.remove(name)
  }

  /// Takes the file `name` and parses it with `read`, or returns `None` where there is none to take.
  ///
  /// # Errors
  ///
  /// Returns the errors of `read`.
  pub(crate) fn take_read<F>(
    &mut self,
    name: &str,
    read: impl FnOnce(Vec<u8>) -> XrfResult<F>,
  ) -> XrfResult<Option<F>> {
    self.take(name).map(read).transpose()
  }

  /// Parses the file `name` with `read` without taking it, or returns `None` where there is none to take.
  ///
  /// Use it for a file that a later step decompiles.
  ///
  /// # Errors
  ///
  /// Returns the errors of `read`.
  pub(crate) fn peek_read<F>(&self, name: &str, read: impl FnOnce(Vec<u8>) -> XrfResult<F>) -> XrfResult<Option<F>> {
    self.files.get(name).cloned().map(read).transpose()
  }

  /// Returns the compiled bundle, reading it on the first call, or `None` where the level has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the bundle does not read.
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

  /// Returns whether the level has the file `name`, taken or not.
  pub(crate) fn holds(&self, name: &str) -> bool {
    self.recorded.iter().any(|source| source.file == name)
  }

  /// Returns those of `names` the level has, in the same order.
  pub(crate) fn get_held(&self, names: &[&'static str]) -> Vec<&'static str> {
    names.iter().copied().filter(|name| self.holds(name)).collect()
  }

  /// Returns the sidecar's records of all sources.
  pub(crate) fn get_recorded(&self) -> &[LevelSceneSource] {
    &self.recorded
  }
}
