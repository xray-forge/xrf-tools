use std::time::{Duration, Instant};

use xrf_game_body::SkeletonSource;
use xrf_game_config::{ConfigIssues, ConfigSource};

use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;
use crate::spawn::game_definitions::GameDefinitions;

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
  /// Reads every kind of definition checked today from `configs`: what `definitions` do not say yet of
  /// the weapons, their hands' model through `skeletons`, and the item and creature sections they leave out.
  pub fn run_all(
    configs: &dyn ConfigSource,
    skeletons: &dyn SkeletonSource,
    definitions: &GameDefinitions,
  ) -> Vec<Self> {
    vec![
      Self::run("weapons", |issues| {
        GameWeaponConfigs::read(configs, &definitions.weapons, skeletons, issues);
      }),
      Self::run("items", |issues| {
        if let Some(issue) = definitions.items.check_sections(configs.get_system()) {
          issues.push(issue);
        }
      }),
      Self::run("creatures", |issues| {
        if let Some(issue) = definitions.creatures.check_sections(configs.get_system()) {
          issues.push(issue);
        }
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
