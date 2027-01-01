use serde::Serialize;
use xrf_vfs::XrayAsset;

use crate::descriptor::{XrayBumpOutcome, XrayMaterialBump, XrayMaterialDeclaration, XrayMaterialDetail};

/// Resolved material the renderer builds for one texture.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct XrayMaterialDescriptor {
  /// Descriptor file the declaration was read from, a level's own before the shared one; `None` when no root has one.
  pub descriptor: Option<XrayAsset>,
  pub declaration: XrayMaterialDeclaration,
  /// Bound pair, present exactly when the declaration is [`XrayMaterialDeclaration::Declared`].
  pub bump: Option<XrayMaterialBump>,
  pub outcome: XrayBumpOutcome,
  /// Detail texture the descriptor names, when the engine reads the descriptor; a level's descriptor without a live one
  /// keeps the live one of the shared descriptor.
  pub detail: Option<XrayMaterialDetail>,
  /// Lighting model of the texture's surfaces, `m_material`: the class plus its weight, or [`Self::DEFAULT_MATERIAL`]
  /// when no descriptor is read or its weight is no number (`TextureDescrManager.cpp`).
  pub material: f32,
}

impl XrayMaterialDescriptor {
  /// Material a `CTexture` has until a descriptor sets one (`SH_Texture.cpp`).
  pub const DEFAULT_MATERIAL: f32 = 1.0;

  /// Creates the material of a texture without a descriptor, as most are.
  pub fn undeclared() -> Self {
    Self::flat(None, XrayMaterialDeclaration::NoDescriptor)
  }

  /// Creates a material from which the engine reads nothing, with neither a bump pair nor a detail.
  pub fn flat(descriptor: Option<XrayAsset>, declaration: XrayMaterialDeclaration) -> Self {
    Self {
      descriptor,
      declaration,
      bump: None,
      outcome: XrayBumpOutcome::Flat,
      detail: None,
      material: Self::DEFAULT_MATERIAL,
    }
  }

  /// Returns whether `LoadTHM` skips the whole descriptor because of its texture type.
  pub fn is_engine_skipped(&self) -> bool {
    matches!(self.declaration, XrayMaterialDeclaration::TypeDisqualified { .. })
  }

  /// Returns whether a `.thm` was found but could not be parsed.
  pub fn is_unreadable(&self) -> bool {
    matches!(self.declaration, XrayMaterialDeclaration::Unreadable { .. })
  }

  /// Returns whether the engine applies a detail texture: one is named and at least one of its two flags is set.
  pub fn is_detail_associated(&self) -> bool {
    self.detail.as_ref().is_some_and(|detail| detail.usage.is_some())
  }
}
