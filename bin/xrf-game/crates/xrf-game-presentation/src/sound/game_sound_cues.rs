use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::{SoundCue, SoundKind, SoundReference};
use xrf_game_objects::ObjectId;
use xrf_sound_definition::{SoundDefinition, SoundDefinitions, SoundLayer};
use xrf_world::{WorldOneShotSound, WorldSoundKind, WorldSoundSettings};

use crate::sound::game_sound_variety::GameSoundVariety;

/// Turns the sound cues of the loop into one-off sounds, as X-Ray's `CStepManager` and `HUD_SOUND_ITEM` do.
///
/// The viewed actor's own steps, weapon and item sounds play in 2D at the listener (`sm_2D`), and every other cue plays
/// in the level.
#[derive(Debug)]
pub(crate) struct GameSoundCues {
  /// First-person volume factor of steps (`[hud_sound] hud_step_sound_vol_k`).
  step_volume: f32,
  /// First-person volume factor of weapons (`[hud_sound] hud_sound_vol_k`).
  hud_volume: f32,
  definitions: Arc<SoundDefinitions>,
  variety: GameSoundVariety,
}

impl GameSoundCues {
  /// Section holding the first-person volumes.
  const SECTION: &'static str = "hud_sound";
  const STEP_VOLUME_KEY: &'static str = "hud_step_sound_vol_k";
  const HUD_VOLUME_KEY: &'static str = "hud_sound_vol_k";

  /// Creates the converter of cues that name sounds of `definitions`, with the factors from `system`'s `[hud_sound]`, 1
  /// when unset, as `InitHudSoundSettings` does.
  ///
  /// A mistyped one is added to `issues`.
  pub(crate) fn of_system(system: &ConfigFile, definitions: Arc<SoundDefinitions>, issues: &mut ConfigIssues) -> Self {
    let [step_volume, hud_volume]: [f32; 2] =
      system
        .read_section(Self::SECTION, issues)
        .map_or([1.0, 1.0], |mut section| {
          [
            section.read_or(Self::STEP_VOLUME_KEY, 1.0),
            section.read_or(Self::HUD_VOLUME_KEY, 1.0),
          ]
        });

    Self {
      step_volume,
      hud_volume,
      definitions,
      variety: GameSoundVariety::new(),
    }
  }

  /// Shares the sound definitions that cues name.
  pub(crate) fn share_definitions(&self) -> Arc<SoundDefinitions> {
    Arc::clone(&self.definitions)
  }

  /// Returns the one-off sounds of `cue`, one for each layer of a sound definition, in 2D when `listener` is the object
  /// that makes it.
  ///
  /// A 2D step or weapon sound is scaled by its first-person factor. An item's use is not scaled, as X-Ray plays
  /// `use_sound` for the viewed actor. A collision or an explosion always plays in the level.
  pub(crate) fn hear(&mut self, cue: &SoundCue, listener: Option<ObjectId>) -> Vec<WorldOneShotSound> {
    let (kind, own_volume): (WorldSoundKind, Option<f32>) = match cue.kind {
      SoundKind::Step => (WorldSoundKind::Footstep, Some(self.step_volume)),
      SoundKind::Collision => (WorldSoundKind::Impact, None),
      SoundKind::Explosion => (WorldSoundKind::Explosion, None),
      SoundKind::WeaponDraw
      | SoundKind::WeaponHolster
      | SoundKind::WeaponShot
      | SoundKind::WeaponStrike
      | SoundKind::WeaponEmptyClick
      | SoundKind::WeaponReload => (WorldSoundKind::Weapon, Some(self.hud_volume)),
      SoundKind::ItemUse => (WorldSoundKind::Item, Some(1.0)),
    };
    let own_volume: Option<f32> = own_volume.filter(|_| listener == Some(cue.object));
    let place = |reference: &str| WorldOneShotSound {
      reference: String::from(reference),
      kind,
      // A 2D sound's position is relative to the listener, so zero plays it centred.
      position: own_volume.map_or(cue.position.to_array(), |_| [0.0; 3]),
      is_2d: own_volume.is_some(),
      volume: cue.volume * own_volume.unwrap_or(1.0),
      frequency: 1.0,
      settings: None,
    };

    match &cue.reference {
      SoundReference::Path(path) => vec![place(path)],
      SoundReference::Definition(name) => self
        .definitions
        .sounds
        .get(name)
        .map(|sound| Self::play(&mut self.variety, name, sound, place))
        .unwrap_or_default(),
    }
  }

  /// Returns a play of every layer of `sound`, named `name`, each put where `place` puts a recording. The layers share
  /// one change of pitch and volume, so they stay together.
  fn play(
    variety: &mut GameSoundVariety,
    name: &str,
    sound: &SoundDefinition,
    place: impl Fn(&str) -> WorldOneShotSound,
  ) -> Vec<WorldOneShotSound> {
    let frequency: f32 = variety.vary(sound.pitch_variation);
    let volume: f32 = variety.vary(sound.volume_variation);

    sound
      .layers
      .iter()
      .enumerate()
      .filter_map(|(index, layer): (usize, &SoundLayer)| {
        let placed: WorldOneShotSound = place(variety.pick(name, index, &layer.files)?);

        Some(WorldOneShotSound {
          volume: placed.volume * volume,
          frequency,
          settings: Some(WorldSoundSettings {
            min_distance: layer.min_distance,
            max_distance: layer.max_distance,
            base_volume: layer.volume,
            is_occluded: layer.is_occluded,
          }),
          ..placed
        })
      })
      .collect()
  }
}
