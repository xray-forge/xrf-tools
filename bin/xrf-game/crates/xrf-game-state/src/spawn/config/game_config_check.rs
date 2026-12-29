use std::time::{Duration, Instant};

use xrf_game_body::SkeletonSource;
use xrf_game_config::{ConfigIssues, ConfigSource};

use crate::spawn::config::game_player_config::GamePlayerConfig;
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
  /// Section of the player's creature in the games of X-Ray.
  const ACTOR_SECTION: &'static str = "actor";

  /// Checks the weapons, with their hands' model read through `skeletons`, the item, creature and entity sections that
  /// `definitions` leave undefined, the custom data files of the entities, and the creatures that new games are played
  /// as.
  pub fn run_all(
    configs: &dyn ConfigSource,
    skeletons: &dyn SkeletonSource,
    definitions: &GameDefinitions,
  ) -> Vec<Self> {
    vec![
      Self::run("weapons", |issues| {
        GameWeaponConfigs::read(configs, &definitions.weapons, Self::ACTOR_SECTION, skeletons, issues);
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
      Self::run("entities", |issues| {
        if let Some(issue) = definitions.entities.check_sections(configs.get_system()) {
          issues.push(issue);
        }

        definitions.entities.check_custom_data(configs, issues);
      }),
      Self::run("new games", |issues| {
        for actor in definitions
          .new_games
          .iter()
          .filter_map(|(_, game)| game.actor.as_deref())
        {
          GamePlayerConfig::read(configs, actor, issues);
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
