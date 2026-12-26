use serde::Serialize;

use crate::addon::{WeaponAddon, WeaponAddonBone, WeaponAddonKind, WeaponAddonKindEntry, WeaponAddonStatus};

/// Addons of one kind that a weapon takes.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddonSlot {
  pub kind: WeaponAddonKind,
  pub status: WeaponAddonStatus,
  /// Fitting items in config order; empty unless the status is [`WeaponAddonStatus::Attachable`].
  pub addons: Vec<WeaponAddon>,
  /// Bones the addon shows or hides; the model may lack them.
  pub bones: Vec<WeaponAddonBone>,
}

impl WeaponAddonSlot {
  /// Bone shown without a scope that draws as its own model, such as iron sights. Its pair, `wpn_scoped_unhide`, is
  /// shown with the scope, such as its mount.
  const SCOPED_HIDE_BONE: &'static str = "wpn_scoped_hide";
  const SCOPED_UNHIDE_BONE: &'static str = "wpn_scoped_unhide";

  /// Creates the slot of the kind in `entry`. `is_scope_own_model` tells whether the weapon's scope draws as its own
  /// model (`modular_attachments`).
  pub fn new(
    entry: &WeaponAddonKindEntry,
    status: WeaponAddonStatus,
    addons: Vec<WeaponAddon>,
    is_scope_own_model: bool,
  ) -> Self {
    Self {
      kind: entry.kind,
      status,
      addons,
      bones: Self::list_bones(
        entry,
        status,
        is_scope_own_model && entry.kind == WeaponAddonKind::Scope,
      ),
    }
  }

  /// Returns the bones the addon shows or hides. With `is_own_model` its own bone stays hidden, and an attachable one
  /// swaps the scoped pair.
  fn list_bones(entry: &WeaponAddonKindEntry, status: WeaponAddonStatus, is_own_model: bool) -> Vec<WeaponAddonBone> {
    let mut bones: Vec<WeaponAddonBone> = entry
      .bones
      .iter()
      .map(|name| WeaponAddonBone {
        name,
        is_shown_fitted: !is_own_model,
        is_shown_bare: false,
      })
      .collect();

    if is_own_model && status == WeaponAddonStatus::Attachable {
      bones.extend([
        WeaponAddonBone {
          name: Self::SCOPED_HIDE_BONE,
          is_shown_fitted: false,
          is_shown_bare: true,
        },
        WeaponAddonBone {
          name: Self::SCOPED_UNHIDE_BONE,
          is_shown_fitted: true,
          is_shown_bare: false,
        },
      ]);
    }

    bones
  }
}
