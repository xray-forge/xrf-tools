use serde::Serialize;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_job::parallel::prelude::*;
use xrf_material::{XrayMaterialDescriptor, XrayMaterialResolver};
use xrf_vfs::{XrayAsset, XrayAssetType, XrayRoots, XraySearch};

use crate::browse::{TextureBadges, TextureBumpPair};

/// One descriptor's contribution to the tree: its badges, and the pair it names so both halves fold under it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureMaterialSummary {
  /// The reference of the texture the descriptor describes.
  pub reference: String,
  /// The pair the engine will try to bind, when the declaration is one it reads.
  pub bump: Option<TextureBumpPair>,
  pub badges: TextureBadges,
}

impl TextureMaterialSummary {
  /// What a material's descriptor makes of the texture `reference` names.
  pub(crate) fn of(reference: String, material: &XrayMaterialDescriptor) -> Self {
    Self {
      reference,
      bump: material.bump.as_ref().map(|bump| TextureBumpPair {
        bump: bump.bump.reference.clone(),
        companion: bump.companion.reference.clone(),
      }),
      badges: TextureBadges::of(material),
    }
  }

  /// Summarizes every descriptor a root set holds, through the one snapshot they were listed from.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be planned or mounted.
  pub(crate) fn sweep_roots(assets: &AssetMountState, roots: &XrayRoots) -> TauriResult<Vec<Self>> {
    let search: XraySearch = assets.search(roots)?;

    Ok(Self::sweep(&search, &search.list_assets(XrayAssetType::Thm)))
  }

  /// Summarizes the given descriptors the way `LoadTHM` reads them, in the order given.
  pub(crate) fn sweep(search: &XraySearch, descriptors: &[XrayAsset]) -> Vec<Self> {
    descriptors
      .par_iter()
      .filter_map(|descriptor| {
        Some(Self::of(
          descriptor.to_reference()?,
          &XrayMaterialResolver::describe_descriptor(search, descriptor),
        ))
      })
      .collect()
  }
}
