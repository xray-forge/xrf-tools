use serde::Serialize;

use crate::addon::WeaponBoneVisibility;

/// Bone of a weapon's model that an addon shows or hides, with every bone under it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddonBone {
  pub name: &'static str,
  /// Whether the bone is shown with the addon fitted; false for an addon drawn as its own model.
  pub is_shown_fitted: bool,
  /// Whether the bone is shown without the addon, such as iron sights that a scope replaces.
  pub is_shown_bare: bool,
}

impl WeaponAddonBone {
  /// Returns the bone's visibility with the addon fitted or not.
  pub fn to_visibility(self, is_fitted: bool) -> WeaponBoneVisibility {
    WeaponBoneVisibility {
      bone: self.name,
      is_visible: if is_fitted {
        self.is_shown_fitted
      } else {
        self.is_shown_bare
      },
    }
  }
}
