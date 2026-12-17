use std::sync::Arc;
use std::time::Instant;

use xrf_game_body::SkeletonSource;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_weapons::{HandsMotion, HandsMotions, WeaponConfigs};
use xrf_visual::{AnimatedSkeleton, AnimationClipInfo};

/// Reads the firearms a new game runs from the tree's configs, their hud motions timed by the motions of the hands
/// `[actor_hud_05]` draws, as `player_hud::load_default` loads them.
pub(crate) struct GameWeaponConfigs;

impl GameWeaponConfigs {
  /// Reads every firearm section of `configs` with the motions of the hands' model, whose skeleton `skeletons` reads;
  /// firearms keep no timed motion where the hands do not read, each state then lasting the missing motion's time.
  pub(crate) fn read(configs: &dyn ConfigSource, skeletons: &dyn SkeletonSource) -> WeaponConfigs {
    let started: Instant = Instant::now();
    let motions: HandsMotions = Self::read_hands_visual(configs)
      .map_or_else(HandsMotions::default, |visual| Self::read_motions(&visual, skeletons));
    let weapons: WeaponConfigs = WeaponConfigs::read(configs.get_system(), &motions);

    log::info!("Weapons read in {:.1?}", started.elapsed());

    weapons
  }

  /// The hands' model, as `player_hud::load` reads its section, each issue with it said as a warning; `None` where it
  /// names none.
  fn read_hands_visual(configs: &dyn ConfigSource) -> Option<String> {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let visual: Option<String> = configs
      .get_system()
      .require_section(HandsMotions::DEFAULT_SECTION, &mut issues)
      .and_then(|mut section| section.require::<String>(HandsMotions::VISUAL_KEY));

    for issue in &issues {
      log::warn!("Weapon hands: {issue}");
    }

    visual
  }

  /// The motions of the hands' model `visual` by name in lowercase, as the engine lowers every name a library holds
  /// and finds a motion by the name a config writes unchanged; none, with a warning, where its skeleton does not read.
  fn read_motions(visual: &str, skeletons: &dyn SkeletonSource) -> HandsMotions {
    let skeleton: Arc<AnimatedSkeleton> = match skeletons.read_skeleton(visual) {
      Ok(skeleton) => skeleton,
      Err(error) => {
        log::warn!("Weapon hands '{visual}' play no motion, so no weapon state is timed: {error}");

        return HandsMotions::default();
      }
    };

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
