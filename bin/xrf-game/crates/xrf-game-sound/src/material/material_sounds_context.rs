use xrf_game_contract::SoundCue;
use xrf_game_world::{Persistent, RandomStreams, Store};

use crate::contact::material_contact::MaterialContact;
use crate::hooks::sound_hooks::SoundHooks;
use crate::material::last_step_sound::LastStepSound;
use crate::material::material_sound_table::MaterialSoundTable;
use crate::material::material_sounds_config::MaterialSoundsConfig;

/// Input and output of a material sounds step.
pub struct MaterialSoundsContext<'a> {
  /// Sounds of each material pair, read from the tree at the start of the game.
  pub table: &'a MaterialSoundTable,
  pub config: &'a MaterialSoundsConfig,
  /// Last step sound of each object.
  pub last_steps: &'a mut Store<LastStepSound, Persistent>,
  /// Random streams of the game; each contact draws from its object's.
  pub random: &'a mut RandomStreams,
  /// Contacts of this tick, in the order they happened.
  pub contacts: &'a [MaterialContact],
  pub hooks: &'a SoundHooks,
  pub cues: &'a mut Vec<SoundCue>,
}
