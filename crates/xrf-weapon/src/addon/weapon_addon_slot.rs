use serde::Serialize;

use crate::addon::{WeaponAddon, WeaponAddonBone, WeaponAddonKind, WeaponAddonKindEntry, WeaponAddonStatus};

/// A weapon's place for one kind of addon.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAddonSlot {
  pub kind: WeaponAddonKind,
  pub status: WeaponAddonStatus,
  /// The items that fit, in the config's order; none but for [`WeaponAddonStatus::Attachable`].
  pub addons: Vec<WeaponAddon>,
  /// The bones of the weapon's model it shows or hides, whether or not the model has them.
  pub bones: Vec<WeaponAddonBone>,
}

impl WeaponAddonSlot {
  /// The bones a weapon whose scope is its own model shows without one, such as its iron sights, and with one, such as
  /// its mount.
  const SCOPED_HIDE_BONE: &'static str = "wpn_scoped_hide";
  const SCOPED_UNHIDE_BONE: &'static str = "wpn_scoped_unhide";

  /// The place of the kind `entry` tells of, taking `addons` where `status` lets any be attached. `is_scope_own_model`
  /// says whether the weapon's scope draws as a model of its own (`modular_attachments`).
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

  /// The bones it shows or hides. An addon that `is_own_model` draws over its bone, and an attachable one swaps the
  /// scoped pair.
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
