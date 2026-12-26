use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_objects::ObjectId;
use xrf_world::{WorldOneShotSound, WorldSoundKind};

/// Turns the sound cues of the loop into one-off sounds, as X-Ray's `CStepManager` and `HUD_SOUND_ITEM` do.
///
/// The viewed actor's own steps, weapon and item sounds play in 2D at the listener (`sm_2D`), and every other cue plays
/// in the level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameSoundCues {
  /// First-person volume factor of steps (`[hud_sound] hud_step_sound_vol_k`).
  step_volume: f32,
  /// First-person volume factor of weapons (`[hud_sound] hud_sound_vol_k`).
  hud_volume: f32,
}

impl GameSoundCues {
  /// Section holding the first-person volumes.
  const SECTION: &'static str = "hud_sound";
  const STEP_VOLUME_KEY: &'static str = "hud_step_sound_vol_k";
  const HUD_VOLUME_KEY: &'static str = "hud_sound_vol_k";

  /// Reads the factors from `system`'s `[hud_sound]`, 1 when unset, as `InitHudSoundSettings` does.
  ///
  /// A mistyped one is added to `issues`.
  pub(crate) fn of_system(system: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    system.read_section(Self::SECTION, issues).map_or_else(
      || Self::new(1.0, 1.0),
      |mut section| {
        Self::new(
          section.read_or(Self::STEP_VOLUME_KEY, 1.0),
          section.read_or(Self::HUD_VOLUME_KEY, 1.0),
        )
      },
    )
  }

  /// Creates the converter with the first-person factors `step_volume` and `hud_volume`.
  pub(crate) fn new(step_volume: f32, hud_volume: f32) -> Self {
    Self {
      step_volume,
      hud_volume,
    }
  }

  /// Returns the one-off sound of `cue`, in 2D when `listener` is the object that makes it.
  ///
  /// A 2D step or weapon sound is scaled by its first-person factor. An item's use is not scaled, as X-Ray plays
  /// `use_sound` for the viewed actor. A collision always plays in the level.
  pub(crate) fn hear(&self, cue: &SoundCue, listener: Option<ObjectId>) -> WorldOneShotSound {
    let (kind, own_volume): (WorldSoundKind, Option<f32>) = match cue.kind {
      SoundKind::Step => (WorldSoundKind::Footstep, Some(self.step_volume)),
      SoundKind::Collision => (WorldSoundKind::Impact, None),
      SoundKind::WeaponDraw
      | SoundKind::WeaponHolster
      | SoundKind::WeaponShot
      | SoundKind::WeaponEmptyClick
      | SoundKind::WeaponReload => (WorldSoundKind::Weapon, Some(self.hud_volume)),
      SoundKind::ItemUse => (WorldSoundKind::Item, Some(1.0)),
    };

    if let Some(own_volume) = own_volume
      && listener == Some(cue.object)
    {
      return WorldOneShotSound {
        reference: cue.reference.clone(),
        kind,
        // A 2D sound's position is relative to the listener, so zero plays it centred.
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
