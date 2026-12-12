use xrf_game_objects::ObjectId;
use xrf_game_sound::{SoundCue, SoundCueKind};
use xrf_world::{WorldOneShotSound, WorldSoundKind};

/// Plays the sound cues the loop chose, deciding only where they are heard from, as X-Ray's `CStepManager` and
/// `HUD_SOUND_ITEM` do: the viewed actor's own steps, weapon and item use sounds play from the listener (`sm_2D`) at
/// their volume times the first-person step or hud volume, a use's unscaled, and every other cue plays in the level where the loop placed it at its
/// own volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameSoundCues {
  /// First-person step volume against its power (`[hud_sound] hud_step_sound_vol_k`).
  step_volume: f32,
  /// First-person weapon volume against its own (`[hud_sound] hud_sound_vol_k`).
  hud_volume: f32,
}

impl GameSoundCues {
  /// Creates the player of cues with the first-person `step_volume` and `hud_volume`.
  pub fn new(step_volume: f32, hud_volume: f32) -> Self {
    Self {
      step_volume,
      hud_volume,
    }
  }

  /// Returns the one-shot sound of `cue`, heard from the listener when `listener` is the object making it.
  pub fn hear(&self, cue: &SoundCue, listener: Option<ObjectId>) -> WorldOneShotSound {
    let (kind, own_volume): (WorldSoundKind, Option<f32>) = match cue.kind {
      SoundCueKind::Footstep => (WorldSoundKind::Footstep, Some(self.step_volume)),
      SoundCueKind::Impact => (WorldSoundKind::Impact, None),
      SoundCueKind::Weapon => (WorldSoundKind::Weapon, Some(self.hud_volume)),
      SoundCueKind::Use => (WorldSoundKind::Item, Some(1.0)),
    };

    if let Some(own_volume) = own_volume
      && listener == Some(cue.object)
    {
      return WorldOneShotSound {
        reference: cue.reference.clone(),
        kind,
        // A 2D sound's place is from the listener, not in the level: at the listener itself it plays centred.
        position: [0.0; 3],
        is_2d: true,
        volume: cue.volume * own_volume,
      };
    }

    WorldOneShotSound {
      reference: cue.reference.clone(),
      kind,
      position: cue.position.to_array(),
      is_2d: false,
      volume: cue.volume,
    }
  }
}
