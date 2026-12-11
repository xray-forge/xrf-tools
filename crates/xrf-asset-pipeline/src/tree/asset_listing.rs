use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::{XrayAsset, XrayCollisionSite, XrayLogicalPath, XrayPathCollision, XraySearch, XraySkippedMount};

use crate::record::{BuildRecord, RawdataRecord};
use crate::rule::{AssetRefusal, AssetRule};

/// Every file a search reaches that is to be accounted for: all but what stands beside a tree, which a repository, an
/// editor or the host keeps there, and the pipeline's own records.
#[derive(Default)]
pub(crate) struct AssetListing {
  /// In the order of their paths.
  pub(crate) assets: Vec<XrayAsset>,
  /// The assets another loose file answers to the path of: which of the two the tree means cannot be told. A shipped
  /// volume holding such a pair is left be, as nobody edits it and the game reads the one.
  ambiguous: HashMap<XrayLogicalPath, AssetRefusal>,
}

impl AssetListing {
  /// What git's own files and folders are named by.
  const GIT_PREFIX: &'static str = ".git";

  /// The names a Mac and an editor leave in the folders they show.
  const HOST_NAMES: [&'static str; 2] = [".ds_store", ".idea"];

  /// What a repository describes itself with, at its root.
  const REPOSITORY_FILES: [&'static str; 5] = ["license", "license.md", "license.txt", "readme.md", "readme.txt"];

  /// The files `search` reaches.
  ///
  /// # Errors
  ///
  /// Returns an error when a source of the search did not open, as what it holds would silently be missing.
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

  /// The rule claiming the listed file at `path`.
  ///
  /// # Errors
  ///
  /// Returns the refusal naming the file where no rule claims it, or another file answers to its path.
  pub(crate) fn claim(&self, path: &XrayLogicalPath) -> Result<AssetRule, AssetRefusal> {
    match self.ambiguous.get(path) {
      Some(refusal) => Err(refusal.clone()),
      None => AssetRule::claim(path),
    }
  }

  /// Whether the file at `path` stands beside a tree's files rather than among them.
  fn is_beside(path: &XrayLogicalPath) -> bool {
    let path: &str = path.as_str();

    path
      .split('\\')
      .any(|name| name.starts_with(Self::GIT_PREFIX) || Self::HOST_NAMES.contains(&name))
      || Self::REPOSITORY_FILES.contains(&path)
      || path == RawdataRecord::FILE_NAME
      || path == BuildRecord::FILE_NAME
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
