use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_material_xray_import::XrayMaterialResolver;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayRoots, XraySearch};

use crate::browse::{TextureCatalogMode, TextureEntry};

/// Textures of a root set, one entry per reference, in reference order.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureCatalog {
  /// Addressing of the rows: by engine reference or by file path.
  pub mode: TextureCatalogMode,
  /// Roots the catalog was listed from; later reads search the same ones.
  pub roots: XrayRoots,
  /// `textures.ltx` of the roots, if any. Its declarations are not read.
  pub textures_ltx: Option<XrayAsset>,
  pub entries: Vec<TextureEntry>,
  /// Count of `.dds` files outside `textures\`, which have no engine reference and are not listed.
  pub outside_textures_count: u32,
  /// Count of loose files whose path is not Unicode, which are not listed.
  pub unnamed_count: u32,
}

impl TextureCatalog {
  /// Lists the textures of a search in the given mode.
  pub fn list(search: &XraySearch, roots: XrayRoots, mode: TextureCatalogMode) -> Self {
    match mode {
      TextureCatalogMode::Roots => Self::list_roots(search, roots),
      TextureCatalogMode::LooseDirectory => Self::list_loose(search, roots),
    }
  }

  /// Lists the textures and descriptors of a search, one entry per reference.
  fn list_roots(search: &XraySearch, roots: XrayRoots) -> Self {
    let mut entries: BTreeMap<String, TextureEntry> = BTreeMap::new();
    let mut outside_textures_count: u32 = 0;

    for asset in search.list_assets(XrayAssetType::Dds) {
      match asset.to_reference() {
        Some(reference) => {
          entries
            .entry(reference.clone())
            .or_insert_with(|| TextureEntry::of_reference(reference))
            .texture = Some(asset);
        }
        None => outside_textures_count += 1,
      }
    }

    for asset in search.list_assets(XrayAssetType::Thm) {
      if let Some(reference) = asset.to_reference() {
        entries
          .entry(reference.clone())
          .or_insert_with(|| TextureEntry::of_reference(reference))
          .descriptor = Some(asset);
      }
    }

    Self {
      mode: TextureCatalogMode::Roots,
      roots,
      textures_ltx: XrayMaterialResolver::find_textures_ltx(search),
      entries: entries.into_values().collect(),
      outside_textures_count,
      unnamed_count: 0,
    }
  }

  /// Lists the textures and descriptors of a plain directory, addressed by file path.
  ///
  /// A file whose path is not Unicode is only counted, since the page could not send its path back.
  fn list_loose(search: &XraySearch, roots: XrayRoots) -> Self {
    let mut entries: BTreeMap<String, TextureEntry> = BTreeMap::new();
    let mut unnamed_count: u32 = 0;

    for (asset_type, is_texture) in [(XrayAssetType::Dds, true), (XrayAssetType::Thm, false)] {
      for asset in search.list_assets(asset_type) {
        let (Some(key), Some(physical)) = (TextureEntry::loose_key(&asset), asset.to_physical_path()) else {
          continue;
        };
        let Some(path) = physical.to_str().map(str::to_owned) else {
          unnamed_count += 1;

          continue;
        };
        let entry: &mut TextureEntry = entries
          .entry(key.clone())
          .or_insert_with(|| TextureEntry::of_file(key, path));

        if is_texture {
          entry.texture = Some(asset);
        } else {
          entry.descriptor = Some(asset);
        }
      }
    }

    Self {
      mode: TextureCatalogMode::LooseDirectory,
      roots,
      textures_ltx: None,
      entries: entries.into_values().collect(),
      outside_textures_count: 0,
      unnamed_count,
    }
  }
}
