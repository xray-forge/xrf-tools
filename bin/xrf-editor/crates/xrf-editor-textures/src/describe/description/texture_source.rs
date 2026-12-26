use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_fs::format_path;
use xrf_vfs::{XrayAssetType, XrayLogicalPath, XrayRootProbe};

use crate::describe::TextureFiles;

/// Address of a texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum TextureSource {
  /// Loose `.dds` or `.thm` on disk, by its filesystem path.
  File { path: String },
  /// Texture of the roots, loose or archived, by its engine reference such as `ston\ston_beton05`.
  Asset { reference: String },
}

impl TextureSource {
  /// Returns the address as given, for logs; [`Self::to_label`] is the display name.
  pub fn label(&self) -> &str {
    match self {
      Self::File { path } => path,
      Self::Asset { reference } => reference,
    }
  }

  /// Returns the path of a file source, for centring the roots on it.
  pub fn physical_path(&self) -> Option<&Path> {
    match self {
      Self::File { path } => Some(Path::new(path)),
      Self::Asset { .. } => None,
    }
  }

  /// Returns the path of the `.dds` of a file source, which may name either file of the texture.
  pub fn to_texture_path(&self) -> Option<PathBuf> {
    Some(TextureFiles::of(self.physical_path()?).texture)
  }

  /// Returns the engine reference, or `None` for a file outside every root's textures.
  pub fn to_reference(&self) -> Option<String> {
    match self {
      Self::Asset { reference } => Some(reference.clone()),
      Self::File { path } => {
        let logical_path: XrayLogicalPath = XrayRootProbe::implied_logical_path(Path::new(path))?;

        [XrayAssetType::Dds, XrayAssetType::Thm]
          .into_iter()
          .find_map(|kind| kind.get_rules()?.to_reference(&logical_path))
      }
    }
  }

  /// Returns the display name: the engine reference, or the file's stem.
  pub fn to_label(&self) -> String {
    self.to_reference().unwrap_or_else(|| match self {
      Self::Asset { reference } => reference.clone(),
      Self::File { path } => Path::new(path).file_stem().map_or_else(
        || format_path(Path::new(path)).to_string(),
        |stem| stem.to_string_lossy().into_owned(),
      ),
    })
  }
}
