use std::time::{Duration, Instant};

use xrf_game_body::SkeletonSource;
use xrf_game_config::{ConfigIssues, ConfigSource};

use crate::spawn::config::game_weapon_configs::GameWeaponConfigs;
use crate::spawn::game_definitions::GameDefinitions;

/// Check of one kind of definition, made with the same reader as a new game and keeping only its issues.
#[derive(Clone, Debug)]
pub struct GameConfigCheck {
  /// Name of the kind, such as `weapons`.
  pub name: &'static str,
  pub issues: ConfigIssues,
  /// Duration of the read.
  pub elapsed: Duration,
}

impl GameConfigCheck {
  /// Checks the weapons, with their hands' model read through `skeletons`, and the item and creature sections
  /// `definitions` leave undefined.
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

        if let Some(issue) = definitions.creatures.check_player(configs.get_system()) {
          issues.push(issue);
        }
      }),
    ]
  }

  /// Runs `read` as the check `name` and times it.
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
