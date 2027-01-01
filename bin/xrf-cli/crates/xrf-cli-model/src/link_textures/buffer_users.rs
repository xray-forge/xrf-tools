use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::XrfResult;
use xrf_gltf::{GltfFormat, parse_uri, read_gltf_document};

/// glTF files of a tree by each file beside them that they keep arrays in. All go by their real paths, whatever links,
/// case or `..` name them by.
#[derive(Debug, Default)]
pub(crate) struct BufferUsers {
  users: BTreeMap<PathBuf, BTreeSet<PathBuf>>,
}

impl BufferUsers {
  /// Reads every glTF file below `root`, not only those of a run. One that is no glTF inside has no arrays to lose.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory or a file does not read, as it may use any of the arrays.
  pub(crate) fn read(root: &Path) -> XrfResult<Self> {
    let mut users: Self = Self::default();

    for path in HostWalk::files_matching(root, |it| GltfFormat::find_by_path(it).is_some()) {
      users.add(&path?)?;
    }

    Ok(users)
  }

  /// Finds a glTF file other than `model` that keeps its arrays in the file at `buffer` too.
  ///
  /// # Errors
  ///
  /// Returns an error when one of the two is not there.
  pub(crate) fn find_other(&self, model: &Path, buffer: &Path) -> XrfResult<Option<&Path>> {
    let model: PathBuf = xrf_fs::canonicalize(model)?;

    Ok(
      self
        .users
        .get(&xrf_fs::canonicalize(buffer)?)
        .into_iter()
        .flatten()
        .map(PathBuf::as_path)
        .find(|it| *it != model),
    )
  }

  fn add(&mut self, path: &Path) -> XrfResult {
    let Ok(document) = read_gltf_document(&xrf_fs::read_file(path, "Model was not read")?) else {
      return Ok(());
    };

    for buffer in document.buffers {
      // One that is not there is used by no one.
      if let Some(buffer) = buffer
        .uri
        .as_deref()
        .and_then(parse_uri)
        .and_then(|it| xrf_fs::canonicalize(path.with_file_name(it)).ok())
      {
        self
          .users
          .entry(buffer)
          .or_default()
          .insert(xrf_fs::canonicalize(path)?);
      }
    }

    Ok(())
  }
}
