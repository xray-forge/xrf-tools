use serde::Serialize;
use xrf_vfs::XrayAsset;

use crate::browse::TextureRole;
use crate::describe::TextureSource;

/// Texture name and its files in the roots.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureEntry {
  /// Row label: an engine reference such as `ston\ston_beton05`, or a loose file's path below its root.
  pub reference: String,
  /// Address that opens this row, accepted by the describe and write commands.
  pub source: TextureSource,
  pub role: TextureRole,
  /// Winning `.dds` of the reference.
  pub texture: Option<XrayAsset>,
  /// Winning `.thm` of the reference.
  pub descriptor: Option<XrayAsset>,
}

impl TextureEntry {
  /// Creates a game tree row, opened by its reference.
  pub(crate) fn of_reference(reference: String) -> Self {
    Self {
      role: TextureRole::of_reference(&reference),
      source: TextureSource::Asset {
        reference: reference.clone(),
      },
      reference,
      texture: None,
      descriptor: None,
    }
  }

  /// Creates a loose directory row, opened by the file at `path`.
  pub(crate) fn of_file(label: String, path: String) -> Self {
    Self {
      role: TextureRole::of_reference(&label),
      source: TextureSource::File { path },
      reference: label,
      texture: None,
      descriptor: None,
    }
  }

  /// Returns the key and label of a loose row: its path below the root, without the extension.
  pub(crate) fn loose_key(asset: &XrayAsset) -> Option<String> {
    let path: &str = asset.get_logical_path().as_str();

    if !asset.get_asset_type()?.get_rules()?.extension.matches(path) {
      return None;
    }

    path.rsplit_once('.').map(|(stem, _)| stem.to_owned())
  }
}
