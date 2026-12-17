#![doc = include_str!("../README.md")]

mod addon;

#[cfg(test)]
mod tests;

pub use crate::addon::{
  WEAPON_ADDON_KINDS, WeaponAddon, WeaponAddonBone, WeaponAddonKind, WeaponAddonKindEntry, WeaponAddonSlot,
  WeaponAddonStatus, WeaponAddons, WeaponBoneVisibility,
};
