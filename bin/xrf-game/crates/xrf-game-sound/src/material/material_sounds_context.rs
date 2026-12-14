use xrf_game_world::{Persistent, RandomStreams, Store};

use crate::contact::material_contact::MaterialContact;
use crate::cue::sound_cue::SoundCue;
use crate::hooks::sound_hooks::SoundHooks;
use crate::material::last_step_sound::LastStepSound;
use crate::material::material_sound_table::MaterialSoundTable;
use crate::material::material_sounds_config::MaterialSoundsConfig;

/// What a material sounds step reads and where its cues go.
pub struct MaterialSoundsContext<'a> {
  /// The sounds of each material pair, read from the tree at the game's start.
  pub table: &'a MaterialSoundTable,
  pub config: &'a MaterialSoundsConfig,
  /// The world's rows of the step sound each object played last.
  pub last_steps: &'a mut Store<LastStepSound, Persistent>,
  /// The game's random streams: each contact draws from its object's own.
  pub random: &'a mut RandomStreams,
  /// Contacts this tick, in the order they happened.
  pub contacts: &'a [MaterialContact],
  pub hooks: &'a SoundHooks,
  pub cues: &'a mut Vec<SoundCue>,
}
