use std::time::{Duration, Instant};

use xrf_game_attributes::AttributeRegistry;
use xrf_game_body::SkeletonSource;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_effects::EffectDefinitions;

use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;

/// One kind of definition of a tree's configs read for its issues alone, by the reader a new game reads it with, so a
/// check refuses what a game would get wrong.
#[derive(Clone, Debug)]
pub struct GameConfigCheck {
  /// What was read, such as `weapons`.
  pub name: &'static str,
  pub issues: ConfigIssues,
  /// How long the read took.
  pub elapsed: Duration,
}

impl GameConfigCheck {
  /// Reads every kind of definition checked today from `configs`: the weapons, their hands' model through `skeletons`,
  /// and the effects.
  pub fn run_all(configs: &dyn ConfigSource, skeletons: &dyn SkeletonSource) -> Vec<Self> {
    vec![
      Self::run("weapons", |issues| {
        GameWeaponConfigs::read(configs, skeletons, issues);
      }),
      Self::run("effects", |issues| {
        EffectDefinitions::read(configs.get_system(), &AttributeRegistry::default(), issues);
      }),
    ]
  }

  /// Runs `read` as the check `name`, timed.
  fn run(name: &'static str, read: impl FnOnce(&mut ConfigIssues)) -> Self {
    let started: Instant = Instant::now();
    let mut issues: ConfigIssues = ConfigIssues::default();

    read(&mut issues);

    Self {
      name,
      issues,
      elapsed: started.elapsed(),
    }
  }
}
