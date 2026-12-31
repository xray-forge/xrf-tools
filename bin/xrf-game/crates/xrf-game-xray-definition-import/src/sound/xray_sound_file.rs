use xrf_error::XrfResult;
use xrf_ltx_project::LtxProject;
use xrf_sound_xray_import::XraySoundImport;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath, XraySearch};

use crate::sound::named_sound::NamedSound;

/// Sound file of a tree, with the settings in its comment.
#[derive(Clone, Debug)]
pub(crate) struct XraySoundFile {
  /// Path under the root of the tree.
  pub(crate) path: String,
  /// What it gives; the reason it gives nothing otherwise.
  pub(crate) sound: Result<NamedSound, String>,
}

impl XraySoundFile {
  /// Directory of the sounds, beside the configs that a project is narrowed to.
  const DIRECTORY: &'static str = "sounds";

  /// Reads every sound of the tree of `project`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched for sounds.
  pub(crate) fn read_all(project: &LtxProject) -> XrfResult<Vec<Self>> {
    let search: XraySearch = project.search().clone().with_prefix(Self::DIRECTORY)?;

    Ok(
      search
        .list_assets(XrayAssetType::Ogg)
        .iter()
        .map(|asset| Self {
          path: String::from(asset.get_logical_path().as_str()),
          sound: Self::read(&search, asset).map_err(|error| error.to_string()),
        })
        .collect(),
    )
  }

  fn read(search: &XraySearch, asset: &XrayAsset) -> XrfResult<NamedSound> {
    let path: &XrayLogicalPath = asset.get_logical_path();

    Ok(NamedSound {
      name: XraySoundImport::name_sound(path.strip_prefix(Self::DIRECTORY)?.unwrap_or(path.as_str()))?,
      imported: XraySoundImport::read_ogg(&search.read_asset(asset)?)?,
    })
  }
}
