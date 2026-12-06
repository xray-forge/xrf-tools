use xrf_game_hooks::HookRegistry;

use crate::contact::material_contact::MaterialContact;
use crate::cue::sound_cue::SoundCue;

/// What a material sounds step reads and where its cues go.
pub struct MaterialSoundsContext<'a> {
  /// Game seed, keying the sound draws.
  pub seed: u64,
  /// Contacts this tick, in the order they happened.
  pub contacts: &'a [MaterialContact],
  pub hooks: &'a HookRegistry,
  pub cues: &'a mut Vec<SoundCue>,
}
