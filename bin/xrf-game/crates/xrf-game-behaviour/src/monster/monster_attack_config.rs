use serde::Serialize;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::monster::monster_jump::MonsterJump;
use crate::monster::monster_strike::MonsterStrike;

/// How a monster section attacks.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct MonsterAttackConfig {
  /// Its strikes on its feet, in the order of their motions' names.
  pub(crate) strikes: Vec<MonsterStrike>,
  /// Its leap; `None` for one that keeps to the ground.
  pub(crate) jump: Option<MonsterJump>,
}

impl MonsterAttackConfig {
  /// The key naming the section of strikes, which marks a section as a monster's.
  const STRIKES_KEY: &'static str = "attack_params";

  /// What the motions of strikes on the feet begin with; the rest are a class's own, such as a bloodsucker's drinking.
  const STANDING: &'static str = "stand_";

  /// The motion each class that leaps strikes by in the air (`HitEntityInJump`): a dog's, a pseudodog's, a cat's, a
  /// chimera's and a giant's, and a snork's, which it strikes by on its feet too.
  const JUMP_MOTIONS: [&'static str; 5] = [
    "jump_ataka_02",
    "run_jamp_1",
    "jump_attack_2",
    "jump_attack_1",
    "stand_attack_2_1",
  ];

  /// Reads how section `name` of `system` attacks; `None` for one that is no monster's.
  pub(crate) fn read(system: &ConfigFile, name: &str, issues: &mut ConfigIssues) -> Option<Self> {
    let strikes_name: &str = system.read_section(name, issues)?.get_text(Self::STRIKES_KEY)?;
    let mut rows: ConfigReader<'_, '_> = system.require_section(strikes_name, issues)?;
    let strikes: Vec<MonsterStrike> = rows
      .get_keys()
      .into_iter()
      .filter(|key| key.starts_with(Self::STANDING))
      .filter_map(|key| MonsterStrike::read(&mut rows, key))
      .collect();
    let jump_strike: Option<MonsterStrike> = Self::JUMP_MOTIONS
      .into_iter()
      .find(|motion| rows.has(motion))
      .and_then(|motion| MonsterStrike::read(&mut rows, motion));

    Some(Self {
      strikes,
      jump: jump_strike.and_then(|strike| MonsterJump::read(&mut system.read_section(name, issues)?, strike)),
    })
  }
}
