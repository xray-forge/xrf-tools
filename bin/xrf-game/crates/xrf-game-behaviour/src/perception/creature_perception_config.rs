use serde::Serialize;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::perception::hearing::creature_hearing::CreatureHearing;

/// How much a creature section remembers by each sense, and what it makes of sounds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub(crate) struct CreaturePerceptionConfig {
  /// Most subjects whose hits it remembers (`DynamicHitCount`); none for a section naming 0.
  pub(crate) hits: usize,
  /// Most sounds of every kind it remembers together (`DynamicSoundsCount`); none for a section naming 0.
  pub(crate) sounds: usize,
  pub(crate) hearing: CreatureHearing,
}

impl Default for CreaturePerceptionConfig {
  /// [`Self::DEFAULT_COUNT`] of each sense, heard as a stalker hears.
  fn default() -> Self {
    Self {
      hits: Self::DEFAULT_COUNT,
      sounds: Self::DEFAULT_COUNT,
      hearing: CreatureHearing::default(),
    }
  }
}

impl CreaturePerceptionConfig {
  const HITS_KEY: &'static str = "DynamicHitCount";

  const SOUNDS_KEY: &'static str = "DynamicSoundsCount";

  /// The keys any of which marks a section as one that perceives in its own way.
  const KEYS: [&'static str; 5] = [
    Self::HITS_KEY,
    Self::SOUNDS_KEY,
    CreatureHearing::STALKER_THRESHOLD_KEY,
    CreatureHearing::FACTORS_KEY,
    CreatureHearing::MONSTER_THRESHOLD_KEY,
  ];

  /// How many a section naming no count remembers: only monsters name none, whose X-Ray memories have no cap
  /// (`CMonsterHitMemory`, `CMonsterSoundMemory`), where stalkers' default of 1 would let a step push out a shot.
  const DEFAULT_COUNT: usize = 32;

  /// Reads section `name` of `system`, a count it lacks or mistypes left at the default; `None` for a section naming
  /// nothing of perception.
  pub(crate) fn read(system: &ConfigFile, name: &str, issues: &mut ConfigIssues) -> Option<Self> {
    let mut section: ConfigReader<'_, '_> = system
      .read_section(name, issues)
      .filter(|section| Self::KEYS.iter().any(|key| section.has(key)))?;
    let hits: usize = Self::read_count(&mut section, Self::HITS_KEY);
    let sounds: usize = Self::read_count(&mut section, Self::SOUNDS_KEY);

    Some(Self {
      hits,
      sounds,
      hearing: CreatureHearing::read(system, name, issues),
    })
  }

  fn read_count(section: &mut ConfigReader<'_, '_>, key: &str) -> usize {
    section.read::<u32>(key).map_or(Self::DEFAULT_COUNT, |count| {
      usize::try_from(count).unwrap_or(usize::MAX)
    })
  }
}
