use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::{XrayAsset, XrayCollisionSite, XrayLogicalPath, XrayPathCollision, XraySearch, XraySkippedMount};

use crate::record::{BuildRecord, RawdataRecord};
use crate::rule::AssetRefusal;

/// Files of a search that the pipeline accounts for: all except its own records and the files that a repository, an
/// editor or the host keeps beside a tree.
#[derive(Default)]
pub(crate) struct AssetListing {
  /// Files ordered by path.
  pub(crate) assets: Vec<XrayAsset>,
  /// Assets whose path another loose file also has, so the tree does not say which is meant. Such a pair inside a
  /// shipped volume is not listed, since nobody edits it and the game reads only one.
  ambiguous: HashMap<XrayLogicalPath, AssetRefusal>,
}

impl AssetListing {
  /// Start of the names of git's own files and directories.
  const GIT_PREFIX: &'static str = ".git";

  /// Names that macOS and editors leave in directories.
  const HOST_NAMES: [&'static str; 2] = [".ds_store", ".idea"];

  /// Files at the root that describe a repository.
  const REPOSITORY_FILES: [&'static str; 5] = ["license", "license.md", "license.txt", "readme.md", "readme.txt"];

  /// Lists the files of `search`.
  ///
  /// # Errors
  ///
  /// Returns an error when a source of the search did not open, since its files would be missing without a word.
  pub(crate) fn of(search: &XraySearch) -> XrfResult<Self> {
    if let Some(skipped) = search.list_skipped_sources().first() {
      let skipped: &XraySkippedMount = skipped;

      return Err(XrfError::invalid(format!(
        "{} was not opened, so its files cannot be accounted for: {}",
        format_path(&skipped.path),
        skipped.reason
      )));
    }

    Ok(Self {
      assets: search
        .list_files()
        .into_iter()
        .filter(|asset| !Self::is_beside(asset.get_logical_path()))
        .collect(),
      ambiguous: search
        .list_collisions()
        .into_iter()
        .filter(|collision| matches!(collision.unreachable, XrayCollisionSite::Loose(_)))
        .map(|collision| (collision.logical_path.clone(), Self::refuse(&collision)))
        .collect(),
    })
  }

  /// Returns the refusal of the file at `path` when another file has the same path.
  pub(crate) fn find_ambiguity(&self, path: &XrayLogicalPath) -> Option<&AssetRefusal> {
    self.ambiguous.get(path)
  }

  /// Returns whether the file at `path` is kept beside a tree and is not one of its files.
  fn is_beside(path: &XrayLogicalPath) -> bool {
    let path: &str = path.as_str();

    path
      .split('\\')
      .any(|name| name.starts_with(Self::GIT_PREFIX) || Self::HOST_NAMES.contains(&name))
      || Self::REPOSITORY_FILES.contains(&path)
      || path == RawdataRecord::FILE_NAME
      || path == BuildRecord::FILE_NAME
      || path.split('\\').next() == Some(BuildRecord::STORE_DIRECTORY)
  }

  fn refuse(collision: &XrayPathCollision) -> AssetRefusal {
    AssetRefusal::new(
      &collision.logical_path,
      format!(
        "{} and {} differ only in case, and the game reads them as one file",
        collision.kept, collision.unreachable
      ),
    )
  }
}
