use std::time::Instant;

use xrf_game_body::SkeletonSource;
use xrf_game_config::{ConfigIssues, ConfigReader, ConfigSource};
use xrf_game_weapons::{HandsMotion, HandsMotions, WeaponConfigs, WeaponDefinitions};
use xrf_visual::{AnimatedSkeleton, AnimationClipInfo};

/// Reads the firearms a new game runs from their definitions and the tree's configs, their hud motions timed by the
/// motions of the hands `[actor_hud_05]` draws, as `player_hud::load_default` loads them.
pub(crate) struct GameWeaponConfigs;

impl GameWeaponConfigs {
  /// Reads every firearm of `definitions` from `configs` with the motions of the hands' model, whose skeleton
  /// `skeletons` reads; firearms keep no timed motion where the hands do not read, each state then lasting the missing
  /// motion's time. What does not read, the hands' model with it, is an issue in `issues`.
  pub(crate) fn read(
    configs: &dyn ConfigSource,
    definitions: &WeaponDefinitions,
    skeletons: &dyn SkeletonSource,
    issues: &mut ConfigIssues,
  ) -> WeaponConfigs {
    let started: Instant = Instant::now();
    let motions: HandsMotions = Self::read_hands(configs, skeletons, issues).unwrap_or_default();
    let weapons: WeaponConfigs = WeaponConfigs::read(configs.get_system(), definitions, &motions, issues);

    log::info!("Weapons read in {:.1?}", started.elapsed());

    weapons
  }

  /// The motions of the hands' model, which `player_hud::load` reads from its section; `None`, as an issue, where the
  /// section names no model or its skeleton does not read.
  fn read_hands(
    configs: &dyn ConfigSource,
    skeletons: &dyn SkeletonSource,
    issues: &mut ConfigIssues,
  ) -> Option<HandsMotions> {
    let mut section: ConfigReader<'_, '_> = configs
      .get_system()
      .require_section(HandsMotions::DEFAULT_SECTION, issues)?;
    let visual: String = section.require(HandsMotions::VISUAL_KEY)?;

    match skeletons.read_skeleton(&visual) {
      Ok(skeleton) => Some(Self::read_motions(&skeleton)),
      Err(error) => {
        section.push_key(
          HandsMotions::VISUAL_KEY,
          format!("'{visual}' plays no motion, so no weapon state is timed: {error}"),
        );

        None
      }
    }
  }

  /// The motions `skeleton` plays by name in lowercase, as the engine lowers every name a library holds and finds a
  /// motion by the name a config writes unchanged.
  fn read_motions(skeleton: &AnimatedSkeleton) -> HandsMotions {
    HandsMotions::new(skeleton.list_motions().into_iter().filter_map(|name| {
      let name: String = name.to_lowercase();
      let info: AnimationClipInfo = skeleton.find_clip_info(&name)?;

      Some((name, Self::read_motion(info)))
    }))
  }

  /// One hands motion as weapon timing reads it: each mark interval by the second it opens at.
  fn read_motion(info: AnimationClipInfo) -> HandsMotion {
    HandsMotion {
      length: info.length,
      speed: info.speed,
      is_stopped_at_end: info.is_stopped_at_end,
      marks: info
        .marks
        .into_iter()
        .flat_map(|(name, intervals)| intervals.into_iter().map(move |(start, _)| (name.clone(), start)))
        .collect(),
    }
  }
}
