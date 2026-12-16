use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{SoundCue, SoundKind};
use xrf_game_objects::ObjectId;
use xrf_world::{WorldOneShotSound, WorldSoundKind};

/// Plays the sound cues the loop chose, deciding only where they are heard from, as X-Ray's `CStepManager` and
/// `HUD_SOUND_ITEM` do: the viewed actor's own steps, weapon and item use sounds play from the listener (`sm_2D`) at
/// their volume times the first-person step or hud volume, a use's unscaled, and every other cue plays in the level
/// where the loop placed it at its own volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameSoundCues {
  /// First-person step volume against its power (`[hud_sound] hud_step_sound_vol_k`).
  step_volume: f32,
  /// First-person weapon volume against its own (`[hud_sound] hud_sound_vol_k`).
  hud_volume: f32,
}

impl GameSoundCues {
  /// Section holding the first-person volumes.
  const SECTION: &'static str = "hud_sound";
  const STEP_VOLUME_KEY: &'static str = "hud_step_sound_vol_k";
  const HUD_VOLUME_KEY: &'static str = "hud_sound_vol_k";

  /// Reads the first-person volumes from `system`'s `[hud_sound]` `hud_step_sound_vol_k` and `hud_sound_vol_k`, 1 when
  /// unset, as `InitHudSoundSettings` reads them; a mistyped one is an issue in `issues`.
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

  /// Creates the player of cues with the first-person `step_volume` and `hud_volume`.
  pub(crate) fn new(step_volume: f32, hud_volume: f32) -> Self {
    Self {
      step_volume,
      hud_volume,
    }
  }

  /// Returns the one-shot sound of `cue`, heard from the listener when `listener` is the object making it: a step
  /// scaled by the first-person step volume (`hud_step_sound_vol_k`), a firearm's sound by the hud volume
  /// (`hud_sound_vol_k`) and an item's use unscaled, as X-Ray plays `use_sound` for the viewed actor alone. A collision
  /// always plays in the level.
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
