//! The addons a weapon takes, and how its model shows them.

mod weapon_addon;
mod weapon_addon_bone;
mod weapon_addon_keys;
mod weapon_addon_kind;
mod weapon_addon_kind_entry;
mod weapon_addon_slot;
mod weapon_addon_status;
mod weapon_addons;
mod weapon_addons_read;
mod weapon_bone_visibility;

pub use weapon_addon::WeaponAddon;
pub use weapon_addon_bone::WeaponAddonBone;
pub use weapon_addon_kind::WeaponAddonKind;
pub use weapon_addon_kind_entry::{WEAPON_ADDON_KINDS, WeaponAddonKindEntry};
pub use weapon_addon_slot::WeaponAddonSlot;
pub use weapon_addon_status::WeaponAddonStatus;
pub use weapon_addons::WeaponAddons;
pub use weapon_bone_visibility::WeaponBoneVisibility;
