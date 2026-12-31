use std::sync::Arc;

use xray_ogf::OgfSkeleton;
use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxResolution, LtxResolveRequest};
use xrf_ltx_project::LtxProject;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath, XraySearch};

use crate::visual::visual_text_source::VisualTextSource;

/// Ini text of a visual's skeleton (`LL_UserData`), resolved.
#[derive(Clone, Debug)]
pub(crate) struct VisualUserData {
  /// Name of the visual in the meshes directory, without its extension.
  pub(crate) visual: String,
  /// Sections of the text; the reason it does not read otherwise.
  pub(crate) sections: Result<Arc<LtxResolution>, String>,
}

impl VisualUserData {
  /// Path under `configs` that a text resolves at; no tree has a config of this name.
  const TEXT_FILE: &'static str = "xrf_visual_user_data.ltx";

  /// Directory of the visuals, beside the configs that a project is narrowed to.
  pub(crate) const MESHES_DIRECTORY: &'static str = "meshes";

  /// Reads the user data of every visual in the meshes directory of the tree of `project`, in the order of their paths.
  /// One without any is left out.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched for visuals.
  pub(crate) fn read_all(project: &LtxProject) -> XrfResult<Vec<Self>> {
    let search: XraySearch = project.search().clone().with_prefix(Self::MESHES_DIRECTORY)?;
    // Most visuals of a kind hold the same text, an include of one file.
    let mut resolved: HashMap<String, Result<Arc<LtxResolution>, String>> = HashMap::new();
    let mut assets: Vec<XrayAsset> = search.list_assets(XrayAssetType::Ogf);

    assets.sort_by(|left, right| left.get_logical_path().as_str().cmp(right.get_logical_path().as_str()));

    let visuals: Vec<Self> = assets
      .iter()
      .filter_map(|asset| {
        let visual: String = asset.to_reference()?;
        let sections: Result<Arc<LtxResolution>, String> = match Self::read_text(&search, asset) {
          Ok(text) => {
            let text: String = text?;

            resolved
              .entry(text)
              .or_insert_with_key(|text| {
                Self::resolve(project, text).map_err(|error| format!("has user data that does not read ({error})"))
              })
              .clone()
          }
          Err(error) => Err(format!("does not read as a model ({error})")),
        };

        Some(Self { visual, sections })
      })
      .collect();

    Ok(visuals)
  }

  fn read_text(search: &XraySearch, asset: &XrayAsset) -> XrfResult<Option<String>> {
    let skeleton: OgfSkeleton = OgfSkeleton::read_from_bytes(search.read_asset(asset)?)?;

    Ok(skeleton.user_data.map(|chunk| chunk.user_data))
  }

  /// Resolves `text` as X-Ray's `create_ini_file` does: its includes from the config directory, a missing one adding
  /// nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when the text or an included config does not read.
  fn resolve(project: &LtxProject, text: &str) -> XrfResult<Arc<LtxResolution>> {
    let logical: XrayLogicalPath = project.config_path(Self::TEXT_FILE)?;
    let source: VisualTextSource<'_, _> = VisualTextSource {
      configs: project.document_source(),
      path: logical.as_str(),
      document: Arc::new(Ltx::read_document_from_str(text)?),
    };

    project
      .get_dialect()
      .resolve(logical.as_str(), &source, LtxResolveRequest::plain())
      .map(Arc::new)
  }
}
