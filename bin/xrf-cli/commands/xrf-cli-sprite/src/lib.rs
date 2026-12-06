#![doc = include_str!("../README.md")]

pub(crate) mod pack_description;
pub(crate) mod pack_equipment;
mod sprite_group;
pub(crate) mod unpack_description;
pub(crate) mod unpack_equipment;
pub(crate) mod verify_equipment;

pub use sprite_group::SpriteGroup;
