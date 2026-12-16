#![doc = include_str!("../README.md")]

pub(crate) mod contact;
pub(crate) mod hooks;
pub(crate) mod material;
pub(crate) mod range;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::contact::material_contact::MaterialContact;
pub use crate::contact::material_contact_kind::MaterialContactKind;
pub use crate::hooks::sound_hooks::{SoundCueModifier, SoundHooks};
pub use crate::material::last_step_sound::LastStepSound;
pub use crate::material::material_sound_set::MaterialSoundSet;
pub use crate::material::material_sound_table::MaterialSoundTable;
pub use crate::material::material_sounds::MaterialSounds;
pub use crate::material::material_sounds_config::MaterialSoundsConfig;
pub use crate::material::material_sounds_context::MaterialSoundsContext;
pub use crate::range::sound_range_cache::SoundRangeCache;
pub use crate::range::sound_range_source::SoundRangeSource;
