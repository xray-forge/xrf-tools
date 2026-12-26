use std::path::{Path, PathBuf};

use serde::Serialize;
use xrf_error::{XrfError, XrfResult};

use crate::asset::{XrayAssetContainer, XrayAssetType};
use crate::path::XrayLogicalPath;

/// Asset resolved by a mount: its engine identity and the container that holds it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayAsset {
  /// Lower-case, backslash-separated engine identity, including the mount's logical base.
  logical_path: XrayLogicalPath,
  /// Physical container that holds the asset.
  container: XrayAssetContainer,
}

impl XrayAsset {
  /// Creates an asset from an engine path and its container.
  pub fn new(logical_path: XrayLogicalPath, container: XrayAssetContainer) -> Self {
    Self {
      logical_path,
      container,
    }
  }

  /// Returns the normalized X-Ray path, including any mount base.
  pub fn get_logical_path(&self) -> &XrayLogicalPath {
    &self.logical_path
  }

  /// Returns the physical container that holds this asset.
  pub fn get_container(&self) -> &XrayAssetContainer {
    &self.container
  }

  /// Consumes the asset and returns its container.
  pub fn into_container(self) -> XrayAssetContainer {
    self.container
  }

  /// Returns the kind this asset's extension identifies, or `None` when the tools do not recognize it.
  pub fn get_asset_type(&self) -> Option<XrayAssetType> {
    XrayAssetType::from_logical_path(self.logical_path.as_str())
  }

  /// Returns whether this asset's extension identifies the requested kind.
  pub fn is_type(&self, asset_type: XrayAssetType) -> bool {
    self.get_asset_type() == Some(asset_type)
  }

  /// Returns the engine reference for this asset, or `None` when its kind has no single home directory.
  pub fn to_reference(&self) -> Option<String> {
    self.get_asset_type()?.get_rules()?.to_reference(&self.logical_path)
  }

  /// Returns the containing tree for a loose asset, or `None` for an archived asset.
  pub fn get_root(&self) -> Option<&Path> {
    match &self.container {
      XrayAssetContainer::Directory { root, .. } => Some(root),
      XrayAssetContainer::Archive { .. } => None,
    }
  }

  /// Returns the host path of a loose asset, or `None` for an archived one.
  pub fn to_physical_path(&self) -> Option<PathBuf> {
    match &self.container {
      XrayAssetContainer::Directory { relative_path, root } => Some(root.join(relative_path)),
      XrayAssetContainer::Archive { .. } => None,
    }
  }

  /// Returns the host path an in-place edit writes to.
  ///
  /// # Errors
  ///
  /// Returns an invalid error naming the asset when it is in an archive.
  pub fn to_writable_path(&self) -> XrfResult<PathBuf> {
    require_writable_path(self.logical_path.as_str(), self.to_physical_path())
  }

  /// Renders the containing tree or archive volume for display.
  pub fn format_container(&self) -> String {
    self.container.format()
  }
}

/// Returns `physical_path` as the path an in-place edit writes to.
///
/// # Errors
///
/// Returns an invalid error naming the file when `physical_path` is absent.
pub fn require_writable_path(logical_path: &str, physical_path: Option<PathBuf>) -> XrfResult<PathBuf> {
  physical_path.ok_or_else(|| {
    XrfError::invalid(format!(
      "Cannot write '{logical_path}': it has no file on disk, being read out of an archive"
    ))
  })
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use crate::asset::{XrayAsset, XrayAssetContainer};
  use crate::path::XrayLogicalPath;

  #[test]
  fn a_directory_asset_answers_a_physical_path() {
    // Built from components: a `\`-joined literal would differ from a joined path on Linux.
    let root: PathBuf = PathBuf::from("gamedata");
    let relative: PathBuf = Path::new("textures").join("wpn").join("wpn_ak74.dds");
    let asset: XrayAsset = XrayAsset::new(
      XrayLogicalPath::new("textures\\wpn\\wpn_ak74.dds").expect("valid logical path"),
      XrayAssetContainer::Directory {
        relative_path: relative,
        root: root.clone(),
      },
    );

    assert_eq!(asset.get_root(), Some(root.as_path()));
    assert_eq!(
      asset.to_physical_path(),
      Some(root.join("textures").join("wpn").join("wpn_ak74.dds"))
    );
    assert_eq!(
      asset.get_logical_path().as_str(),
      "textures\\wpn\\wpn_ak74.dds",
      "the engine identity keeps backslashes on every platform, unlike the host path beside it"
    );
  }

  #[test]
  fn an_asset_answers_the_reference_its_kind_names_it_by() {
    let archive: XrayAssetContainer = XrayAssetContainer::Archive {
      path: Path::new("game").join("db").join("textures"),
    };
    let asset =
      |logical_path: &str| XrayAsset::new(XrayLogicalPath::new(logical_path).expect("valid"), archive.clone());

    assert_eq!(
      asset("textures\\ston\\ston_beton05_bump#.dds")
        .to_reference()
        .as_deref(),
      Some("ston\\ston_beton05_bump#")
    );
    assert_eq!(
      asset("textures\\ston\\ston_beton05.thm").to_reference().as_deref(),
      Some("ston\\ston_beton05"),
      "a descriptor shares the reference of the texture it describes"
    );
    assert_eq!(
      asset("levels\\l01_escape\\lmap#0_1.dds").to_reference(),
      None,
      "a texture outside the textures directory is named by no reference"
    );
    assert_eq!(
      asset("levels\\l01_escape\\level").to_reference(),
      None,
      "a kind without one home has no reference"
    );
  }

  #[test]
  fn an_archived_asset_answers_no_physical_path_rather_than_a_plausible_one() {
    // Archive entries have no physical path, and joining the volume directory to the logical path would invent one.
    let location: XrayAsset = XrayAsset::new(
      XrayLogicalPath::new("textures\\wpn\\wpn_ak74.dds").expect("valid logical path"),
      XrayAssetContainer::Archive {
        path: Path::new("game").join("db").join("textures"),
      },
    );

    assert_eq!(location.get_root(), None);
    assert_eq!(location.to_physical_path(), None);
    assert!(matches!(location.get_container(), XrayAssetContainer::Archive { .. }));
    assert!(location.format_container().ends_with("(archive)"));
  }
}
