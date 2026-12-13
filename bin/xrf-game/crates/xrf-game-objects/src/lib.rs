#![doc = include_str!("../README.md")]

// The archive derive names this crate by path, here as in every crate deriving it.
extern crate self as xrf_game_objects;

pub(crate) mod archive;
pub(crate) mod digest;
pub(crate) mod id;
pub(crate) mod record;
pub(crate) mod registry;
pub(crate) mod teleport;

#[cfg(test)]
mod tests;

/// What the archive derive's code names and its users need not: not an interface of its own.
#[doc(hidden)]
pub mod __private {
  pub use xrf_error::XrfResult;
}

pub use xrf_game_archive_derive::Archived;

pub use crate::archive::archived::Archived;
pub use crate::archive::digest_writer::DigestWriter;
pub use crate::archive::field_digests::FieldDigests;
pub use crate::archive::state_encoder::StateEncoder;
pub use crate::archive::state_handle::StateHandle;
pub use crate::archive::state_key_space::StateKeySpace;
pub use crate::archive::state_keys::StateKeys;
pub use crate::archive::state_read_mode::StateReadMode;
pub use crate::archive::state_read_note::StateReadNote;
pub use crate::archive::state_reader::StateReader;
pub use crate::archive::state_resources::StateResources;
pub use crate::archive::state_writer::StateWriter;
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
pub use crate::teleport::object_teleports::ObjectTeleports;
pub use crate::teleport::teleport_cause::TeleportCause;
pub use crate::teleport::teleport_kind::TeleportKind;
