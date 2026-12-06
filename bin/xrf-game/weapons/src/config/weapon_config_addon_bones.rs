use crate::config::weapon_addon_status::WeaponAddonStatus;
use crate::config::weapon_bone_visibility::WeaponBoneVisibility;
use crate::config::weapon_config::WeaponConfig;

impl WeaponConfig {
  /// The bones of a firearm's model its addons hang from.
  pub const SCOPE_BONE: &'static str = "wpn_scope";
  pub const SILENCER_BONE: &'static str = "wpn_silencer";
  pub const GRENADE_LAUNCHER_BONE: &'static str = "wpn_launcher";

  /// The bones a modular firearm shows without a scope, such as its iron sights, and with one, such as its mount.
  pub const SCOPED_HIDE_BONE: &'static str = "wpn_scoped_hide";
  pub const SCOPED_UNHIDE_BONE: &'static str = "wpn_scoped_unhide";

  /// The addon bones of its first-person model shown or hidden, in the order `CWeapon::UpdateHUDAddonsVisibility` sets
  /// them: a disabled addon hidden, a permanent one shown, an attachable one shown while attached. A modular firearm
  /// hides its scope bone, the scope drawing as a model of its own, and with an attachable scope swaps its scoped pair.
  pub fn list_addon_bones(&self) -> Vec<WeaponBoneVisibility> {
    // todo: Weapons carry no attached addons yet, so every attachable addon counts as detached.
    let is_attached: bool = false;
    let mut bones: Vec<WeaponBoneVisibility> = Vec::with_capacity(5);

    if self.is_modular_attachments {
      bones.push(WeaponBoneVisibility {
        bone: Self::SCOPE_BONE,
        is_visible: false,
      });

      if self.scope_status == WeaponAddonStatus::Attachable {
        bones.push(WeaponBoneVisibility {
          bone: Self::SCOPED_HIDE_BONE,
          is_visible: !is_attached,
        });
        bones.push(WeaponBoneVisibility {
          bone: Self::SCOPED_UNHIDE_BONE,
          is_visible: is_attached,
        });
      }
    } else {
      bones.push(WeaponBoneVisibility {
        bone: Self::SCOPE_BONE,
        is_visible: self.scope_status.is_fitted(is_attached),
      });
    }

    bones.push(WeaponBoneVisibility {
      bone: Self::SILENCER_BONE,
      is_visible: self.silencer_status.is_fitted(is_attached),
    });
    bones.push(WeaponBoneVisibility {
      bone: Self::GRENADE_LAUNCHER_BONE,
      is_visible: self.grenade_launcher_status.is_fitted(is_attached),
    });

    bones
  }
}
