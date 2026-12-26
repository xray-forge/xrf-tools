use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::mount::{FsgameFile, XrayMountMode};
use crate::path::XrayLogicalPath;
use crate::search::XraySearchPlan;

/// SDK installation: the directory of the editors and its `fs.ltx`, which lays out the game's tree and, under
/// `$server_data_root$`, the SDK's authoring tree, rawdata.
///
/// Rawdata is searched apart from gamedata, because both hold `textures\`, `sounds\` and `levels\`.
#[derive(Clone, Debug)]
pub struct XraySdkInstallation {
  file: FsgameFile,
}

impl XraySdkInstallation {
  /// Layout file of the SDK's editors, beside the `fsgame.ltx` that the game they launch reads.
  pub const FILE_NAME: &'static str = "fs.ltx";

  /// Alias of rawdata in the SDK's `fs.ltx`.
  pub const RAWDATA_ALIAS: &'static str = "$server_data_root$";

  /// Label of a rawdata search path.
  pub const RAWDATA_LABEL: &'static str = "rawdata";

  /// Finds the SDK layout file in a directory.
  pub fn find(directory: impl AsRef<Path>) -> Option<PathBuf> {
    Some(directory.as_ref().join(Self::FILE_NAME)).filter(|path| path.is_file())
  }

  /// Reads the SDK layout from the directory of its editors.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory holds no `fs.ltx`, or it cannot be read, decoded, or parsed.
  pub fn read(directory: impl AsRef<Path>) -> XrfResult<Self> {
    let directory: &Path = directory.as_ref();
    let path: PathBuf = Self::find(directory).ok_or_else(|| {
      XrfError::invalid(format!(
        "{} holds no {}, the layout the SDK's editors read",
        format_path(directory),
        Self::FILE_NAME
      ))
    })?;

    Ok(Self::from(FsgameFile::read_file(path)?))
  }

  /// Returns the parsed layout file, for resolving any other alias.
  pub fn get_file(&self) -> &FsgameFile {
    &self.file
  }

  /// Returns the rawdata directory, or `None` when the layout declares none that resolves.
  pub fn get_rawdata_root(&self) -> Option<PathBuf> {
    self.file.resolve(Self::RAWDATA_ALIAS)
  }

  /// Returns the logical path of an alias inside rawdata: `objects` for `$objects$`, empty for rawdata itself, and
  /// `None` when the alias does not resolve or is outside rawdata, as `$game_data$` is.
  ///
  /// # Errors
  ///
  /// Returns an error when the path inside rawdata is not Unicode or not a valid logical path.
  pub fn get_rawdata_prefix(&self, alias: &str) -> XrfResult<Option<String>> {
    let Some(rawdata) = self.get_rawdata_root() else {
      return Ok(None);
    };
    let Some(directory) = self.file.resolve(alias) else {
      return Ok(None);
    };
    let Ok(inside) = directory.strip_prefix(&rawdata) else {
      return Ok(None);
    };

    if inside.as_os_str().is_empty() {
      return Ok(Some(String::new()));
    }

    let segments: Vec<&str> = inside
      .components()
      .map(|component| {
        component.as_os_str().to_str().ok_or_else(|| {
          XrfError::invalid(format!(
            "{alias} lies under rawdata at {}, a path that is not Unicode",
            format_path(&directory)
          ))
        })
      })
      .collect::<XrfResult<_>>()?;

    XrayLogicalPath::normalize(&segments.join("\\")).map(Some)
  }

  /// Plans a search over rawdata alone, mounted as one loose root, so `editor\axis.object` of `$objects$` is found as
  /// `objects\editor\axis.object`.
  ///
  /// # Errors
  ///
  /// Returns an error when the layout declares no rawdata that resolves.
  pub fn to_rawdata_search_plan(&self) -> XrfResult<XraySearchPlan> {
    let rawdata: PathBuf = self.get_rawdata_root().ok_or_else(|| {
      XrfError::invalid(format!(
        "SDK layout at {} declares no {} it can resolve",
        format_path(self.file.get_root()),
        Self::RAWDATA_ALIAS
      ))
    })?;

    XraySearchPlan::new().with_root_mode(Self::RAWDATA_LABEL, rawdata, XrayMountMode::Directory)
  }
}

impl From<FsgameFile> for XraySdkInstallation {
  fn from(file: FsgameFile) -> Self {
    Self { file }
  }
}
