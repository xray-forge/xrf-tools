#![doc = include_str!("../README.md")]

pub(crate) mod digest;
pub(crate) mod id;
pub(crate) mod record;
pub(crate) mod registry;

#[cfg(test)]
mod tests;

pub use crate::digest::state_digest::StateDigest;
pub use crate::digest::state_hasher::StateHasher;
pub use crate::id::id_map::IdMap;
pub use crate::id::object_id::ObjectId;
pub use crate::id::object_table::ObjectTable;
pub use crate::record::object_ammo::ObjectAmmo;
pub use crate::record::object_box::ObjectBox;
pub use crate::record::object_character::ObjectCharacter;
pub use crate::record::object_creature::ObjectCreature;
pub use crate::record::object_group::ObjectGroup;
pub use crate::record::object_item::ObjectItem;
pub use crate::record::object_member::ObjectMember;
pub use crate::record::object_online::ObjectOnline;
pub use crate::record::object_place::ObjectPlace;
pub use crate::record::object_record::ObjectRecord;
pub use crate::record::object_schedule::ObjectSchedule;
pub use crate::record::object_schedule_kind::ObjectScheduleKind;
pub use crate::record::object_switching::ObjectSwitching;
pub use crate::record::object_trader::ObjectTrader;
pub use crate::record::object_visual::ObjectVisual;
pub use crate::record::object_weapon::ObjectWeapon;
pub use crate::registry::object_lifecycle::ObjectLifecycle;
pub use crate::registry::object_registry::ObjectRegistry;
pub use crate::registry::object_release::ObjectRelease;
