use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_gltf::GltfFormat;
use xrf_vfs::{XrayLogicalPath, XrayRootProbe};

use crate::model_file::ModelFile;

/// glTF files that a command was given, with the root of their game data tree.
pub(crate) struct ModelTree {
  pub(crate) root: PathBuf,
  /// Files by path.
  pub(crate) files: Vec<ModelFile>,
  /// What was given, as a place in the tree. Empty for the root itself.
  pub(crate) scope: String,
  /// Whether one file was given.
  pub(crate) is_file: bool,
}

impl ModelTree {
  /// Finds the file at `source`, or every one below it.
  ///
  /// # Errors
  ///
  /// Returns an error when there is none, they are of several trees, or a directory does not read.
  pub(crate) fn find(source: &Path) -> XrfResult<Self> {
    Self::find_with(source, None)
  }

  /// Finds the files as [`Self::find`] does, or none of them when there is a file of the kind `instead`.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::find`].
  pub(crate) fn find_with(source: &Path, instead: Option<XrayExtension>) -> XrfResult<Self> {
    let source: PathBuf = std::path::absolute(source)?;
    let is_file: bool = source.is_file();
    let is_model = |it: &Path| GltfFormat::find_by_path(it).is_some();
    let mut paths: Vec<PathBuf> = HostWalk::files_matching(&source, is_model)
      .into_iter()
      .collect::<XrfResult<_>>()?;

    // A file that is given is not matched by the walk.
    paths.retain(|it| is_model(it));

    let first: PathBuf = match (paths.first(), instead) {
      (Some(first), _) => Some(first.clone()),
      (None, Some(extension)) => HostWalk::files_with(&source, extension)
        .into_iter()
        .collect::<XrfResult<Vec<PathBuf>>>()?
        .into_iter()
        .find(|it| extension.matches_path(it)),
      (None, None) => None,
    }
    .ok_or_else(|| Self::new_missing_error(&source))?;
    let root: PathBuf = XrayRootProbe::implied_root(&first).unwrap_or_else(|| {
      if is_file {
        source.parent().map_or_else(PathBuf::new, Path::to_path_buf)
      } else {
        source.clone()
      }
    });
    let files: Vec<ModelFile> = paths
      .into_iter()
      .map(|path| {
        Ok(ModelFile {
          place: Self::place(&path, &root)?,
          path,
        })
      })
      .collect::<XrfResult<_>>()?;

    Ok(Self {
      scope: xrf_fs::format_portable_path(source.strip_prefix(&root).unwrap_or_else(|_| Path::new(""))),
      root,
      files,
      is_file,
    })
  }

  /// Creates the error that there is nothing to take at `source`.
  pub(crate) fn new_missing_error(source: &Path) -> XrfError {
    XrfError::not_found(format!("No glTF models (.glb or .gltf) at {}", format_path(source)))
  }

  /// Returns the place of a file in its tree.
  fn place(file: &Path, root: &Path) -> XrfResult<XrayLogicalPath> {
    let place: &Path = file.strip_prefix(root).map_err(|_| {
      XrfError::invalid(format!(
        "{} is not in {}: take one game data tree at a time",
        format_path(file),
        format_path(root)
      ))
    })?;

    XrayLogicalPath::new(&xrf_fs::format_portable_path(place))
  }
}
