use serde::Serialize;

use crate::addon::WeaponBoneVisibility;

/// A bone of a weapon's model that an addon shows or hides, with every bone under it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddonBone {
  pub name: &'static str,
  /// Whether it is shown while the addon is fitted: not where the addon draws as a model of its own.
  pub is_shown_fitted: bool,
  /// Whether it is shown without the addon, as iron sights a scope takes the place of are.
  pub is_shown_bare: bool,
}

impl WeaponAddonBone {
  /// The bone on a weapon the addon is fitted to, or is not.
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
