use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_extension::XrayExtension;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::model_place::ModelPlace;

/// X-Ray model or motion bank to import.
#[derive(Clone, Debug)]
pub enum ModelSourceFile {
  /// File of the host at `file`, which need not be in a tree that is searched. `place` is the path it has or is given
  /// below the root of one, as `meshes/a/b.ogf`.
  Host { file: PathBuf, place: String },
  /// File of a searched tree, loose or in an archive.
  Asset(XrayAsset),
}

impl ModelSourceFile {
  /// Lists every model and motion bank that `search` finds under X-Ray's `meshes`.
  ///
  /// # Errors
  ///
  /// Returns an error when the search does not take the directory.
  pub fn list_all(search: &XraySearch) -> XrfResult<Vec<Self>> {
    let search: XraySearch = search.clone().with_prefix(ModelPlace::XRAY_DIRECTORY)?;

    Ok(
      search
        .list_files()
        .into_iter()
        .filter(|it| {
          [XrayExtension::Ogf, XrayExtension::Omf]
            .into_iter()
            .any(|kind| it.get_logical_path().has_extension(kind))
        })
        .map(Self::Asset)
        .collect(),
    )
  }

  /// Returns its path below the root of a tree.
  pub(crate) fn get_place(&self) -> &str {
    match self {
      Self::Host { place, .. } => place,
      Self::Asset(asset) => asset.get_logical_path().as_str(),
    }
  }

  /// Returns what files are imported in the order of: models before motion banks, each by its place. The first model of
  /// a shape gives the others its file, and the first of a skeleton its rig.
  pub(crate) fn get_order(&self) -> (bool, String) {
    (self.is_bank(), self.get_place().replace('/', "\\").to_lowercase())
  }

  /// Returns whether this is a motion bank.
  pub(crate) fn is_bank(&self) -> bool {
    XrayExtension::Omf.matches_path(Path::new(self.get_place()))
  }

  /// Reads its bytes. One of a searched tree is read through `search`.
  ///
  /// # Errors
  ///
  /// Returns an error when it cannot be read.
  pub(crate) fn read(&self, search: &XraySearch) -> XrfResult<Vec<u8>> {
    match self {
      Self::Host { file, .. } => xrf_fs::read_file(file, "X-Ray file was not read"),
      Self::Asset(asset) => search.read_asset(asset),
    }
  }

  /// Writes its path as reports name it: that on the host, or the one in the tree.
  pub(crate) fn format(&self) -> String {
    match self {
      Self::Host { file, .. } => xrf_fs::format_portable_path(file),
      Self::Asset(asset) => asset.get_logical_path().as_str().replace('\\', "/"),
    }
  }
}
