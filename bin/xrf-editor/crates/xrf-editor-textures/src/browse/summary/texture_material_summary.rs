use serde::Serialize;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_job::parallel::prelude::*;
use xrf_material::XrayMaterialDescriptor;
use xrf_material_xray_import::XrayMaterialResolver;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayRoots, XraySearch};

use crate::browse::{TextureBadges, TextureBumpPair};

/// Badges and bump pair of one descriptor, for the texture tree.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureMaterialSummary {
  /// Reference of the described texture.
  pub reference: String,
  /// Pair the engine tries to bind, when it reads the declaration.
  pub bump: Option<TextureBumpPair>,
  pub badges: TextureBadges,
}

impl TextureMaterialSummary {
  /// Summarizes the material of the texture `reference`.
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

  /// Summarizes every descriptor of a root set, listing and reading them from one snapshot.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be planned or mounted.
  pub(crate) fn sweep_roots(assets: &AssetMountState, roots: &XrayRoots) -> TauriResult<Vec<Self>> {
    let search: XraySearch = assets.search(roots)?;

    Ok(Self::sweep(&search, &search.list_assets(XrayAssetType::Thm)))
  }

  /// Summarizes the given descriptors as `LoadTHM` reads them, in the given order.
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
