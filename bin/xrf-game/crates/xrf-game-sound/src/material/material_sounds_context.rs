use xrf_game_world::RandomStreams;

use crate::contact::material_contact::MaterialContact;
use crate::cue::sound_cue::SoundCue;
use crate::hooks::sound_hooks::SoundHooks;

/// What a material sounds step reads and where its cues go.
pub struct MaterialSoundsContext<'a> {
  /// The game's random streams: each contact draws from its object's own.
  pub random: &'a mut RandomStreams,
  /// Contacts this tick, in the order they happened.
  pub contacts: &'a [MaterialContact],
  pub hooks: &'a SoundHooks,
  pub cues: &'a mut Vec<SoundCue>,
}
