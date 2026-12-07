#![doc = include_str!("../README.md")]

pub(crate) mod contact;
pub(crate) mod cue;
pub(crate) mod hooks;
pub(crate) mod material;

#[cfg(test)]
mod tests;

pub use crate::contact::material_contact::MaterialContact;
pub use crate::contact::material_contact_kind::MaterialContactKind;
pub use crate::cue::sound_cue::SoundCue;
pub use crate::cue::sound_cue_kind::SoundCueKind;
pub use crate::hooks::sound_hooks::{SoundCueModifier, SoundHooks};
pub use crate::material::last_step_sound::LastStepSound;
pub use crate::material::material_sound_set::MaterialSoundSet;
pub use crate::material::material_sound_table::MaterialSoundTable;
pub use crate::material::material_sounds::MaterialSounds;
pub use crate::material::material_sounds_config::MaterialSoundsConfig;
pub use crate::material::material_sounds_context::MaterialSoundsContext;
