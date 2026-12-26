use serde::Serialize;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_game_contract::SoundKind;

/// What a creature section makes of the sounds reaching it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CreatureHearing {
  /// A stalker's (`CSoundMemoryManager`): each family of sounds weighed by a factor, kept at `threshold` or over.
  Stalker {
    threshold: f32,
    weapon: f32,
    item: f32,
    npc: f32,
    world: f32,
  },
  /// A monster's (`CBaseMonster::feel_sound_new`): nothing farther than `max_distance` metres, a shot at full strength,
  /// kept at `threshold` or over.
  Monster { threshold: f32, max_distance: f32 },
}

impl Default for CreatureHearing {
  /// A stalker's, as `CSoundMemoryManager::reload` takes it for a section naming none of its keys.
  fn default() -> Self {
    Self::Stalker {
      threshold: Self::DEFAULT_THRESHOLD,
      weapon: Self::DEFAULT_WEAPON_FACTOR,
      item: 1.0,
      npc: 1.0,
      world: 1.0,
    }
  }
}

impl CreatureHearing {
  pub(crate) const STALKER_THRESHOLD_KEY: &'static str = "sound_threshold";

  /// The key naming the section a stalker's factors are read from, its own by default.
  pub(crate) const FACTORS_KEY: &'static str = "sound_perceive_section";

  /// The key only monsters' sections name.
  pub(crate) const MONSTER_THRESHOLD_KEY: &'static str = "SoundThreshold";

  const DEFAULT_THRESHOLD: f32 = 0.05;

  const DEFAULT_WEAPON_FACTOR: f32 = 10.0;

  /// Reads the hearing of creature section `name` of `system`, a monster's where it names a monster's threshold. A
  /// stalker's missing key keeps its default; a monster naming no distance hears as far as sounds carry.
  pub(crate) fn read(system: &ConfigFile, name: &str, issues: &mut ConfigIssues) -> Self {
    let Some(mut section): Option<ConfigReader<'_, '_>> = system.read_section(name, issues) else {
      return Self::default();
    };

    if section.has(Self::MONSTER_THRESHOLD_KEY) {
      return Self::Monster {
        threshold: section.read_or(Self::MONSTER_THRESHOLD_KEY, Self::DEFAULT_THRESHOLD),
        max_distance: section.require_or("max_hear_dist", f32::INFINITY),
      };
    }

    let threshold: f32 = section.read_or(Self::STALKER_THRESHOLD_KEY, Self::DEFAULT_THRESHOLD);
    let factors: &str = section.get_text(Self::FACTORS_KEY).unwrap_or(name);
    let mut factors: Option<ConfigReader<'_, '_>> = system.require_section(factors, issues);
    let mut read_factor = |key: &str, default: f32| {
      factors
        .as_mut()
        .map_or(default, |section| section.read_or(key, default))
    };

    Self::Stalker {
      threshold,
      weapon: read_factor("weapon", Self::DEFAULT_WEAPON_FACTOR),
      item: read_factor("item", 1.0),
      npc: read_factor("npc", 1.0),
      world: read_factor("world", 1.0),
    }
  }

  /// Returns how strong a sound of `kind` reaching it at `strength` from `distance` metres is to it; `None` for one it
  /// does not mark.
  pub(crate) fn weigh(self, kind: SoundKind, distance: f32, strength: f32) -> Option<f32> {
    let (strength, threshold): (f32, f32) = match self {
      Self::Stalker {
        threshold,
        weapon,
        item,
        npc,
        world,
      } => {
        let factor: f32 = match kind {
          SoundKind::Step => npc,
          SoundKind::Collision => world,
          SoundKind::WeaponDraw | SoundKind::WeaponHolster => weapon * item,
          SoundKind::WeaponShot | SoundKind::WeaponEmptyClick | SoundKind::WeaponReload => weapon,
          SoundKind::ItemUse => item,
        };

        (strength * factor, threshold)
      }
      Self::Monster { max_distance, .. } if distance > max_distance => return None,
      Self::Monster { threshold, .. } if kind == SoundKind::WeaponShot => (1.0, threshold),
      Self::Monster { threshold, .. } => (strength, threshold),
    };

    (strength >= threshold).then_some(strength)
  }
}
