use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_vfs::{XrayLogicalPath, XrayRootProbe};

use crate::model_file::ModelFile;

/// glTF files that a command was given, with the root of their game data tree.
pub(crate) struct ModelTree {
  pub(crate) root: PathBuf,
  /// Files by path, at least one.
  pub(crate) files: Vec<ModelFile>,
  /// What was given, as a place in the tree. Empty for the root itself.
  pub(crate) scope: String,
  /// Whether one file was given.
  pub(crate) is_file: bool,
}

impl ModelTree {
  /// Extension of a file.
  pub(crate) const EXTENSION: &'static str = "glb";

  /// Finds the file at `source`, or every one below it.
  ///
  /// # Errors
  ///
  /// Returns an error when there is none, they are of several trees, or a directory does not read.
  pub(crate) fn find(source: &Path) -> XrfResult<Self> {
    let source: PathBuf = std::path::absolute(source)?;
    let is_file: bool = source.is_file();
    let is_model = |it: &Path| {
      it.extension()
        .is_some_and(|it| it.eq_ignore_ascii_case(Self::EXTENSION))
    };
    let paths: Vec<PathBuf> = HostWalk::files_matching(&source, is_model)
      .into_iter()
      .collect::<XrfResult<_>>()?;
    // A file that is given is not matched by the walk.
    let Some(first) = paths.first().filter(|it| is_model(it)) else {
      return Err(XrfError::not_found(format!(
        "No glTF models (.glb) at {}",
        format_path(&source)
      )));
    };
    let root: PathBuf = XrayRootProbe::implied_root(first).unwrap_or_else(|| {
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
