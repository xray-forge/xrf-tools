use std::time::Instant;

use xrf_game_body::SkeletonSource;
use xrf_game_config::{ConfigIssues, ConfigReader, ConfigSource};
use xrf_game_weapons::{HandsMotion, HandsMotions, WeaponConfigs, WeaponDefinitions};
use xrf_visual::{AnimatedSkeleton, AnimationClipInfo};

/// Reader of the firearms of a new game, with HUD motions timed by the hands model of `[actor_hud_05]`
/// (`player_hud::load_default`).
pub(crate) struct GameWeaponConfigs;

impl GameWeaponConfigs {
  /// Reads every firearm of `definitions` from `configs`, timing its motions by the hands' model, read through
  /// `skeletons`.
  ///
  /// Failures are added to `issues`. Without the hands' model, every weapon state lasts the default time of a missing
  /// motion.
  pub(crate) fn read(
    configs: &dyn ConfigSource,
    definitions: &WeaponDefinitions,
    actor: &str,
    skeletons: &dyn SkeletonSource,
    issues: &mut ConfigIssues,
  ) -> WeaponConfigs {
    let started: Instant = Instant::now();
    let motions: HandsMotions = Self::read_hands(configs, skeletons, issues).unwrap_or_default();
    let weapons: WeaponConfigs = WeaponConfigs::read(configs.get_system(), definitions, actor, &motions, issues);

    log::info!("Weapons read in {:.1?}", started.elapsed());

    weapons
  }

  /// Returns the motions of the hands' model (`player_hud::load`); `None`, with an issue, when the section names no
  /// model, or its skeleton does not read or holds no motion.
  fn read_hands(
    configs: &dyn ConfigSource,
    skeletons: &dyn SkeletonSource,
    issues: &mut ConfigIssues,
  ) -> Option<HandsMotions> {
    let mut section: ConfigReader<'_, '_> = configs
      .get_system()
      .require_section(HandsMotions::DEFAULT_SECTION, issues)?;
    let visual: String = section.require(HandsMotions::VISUAL_KEY)?;

    let reason: String = match skeletons.read_skeleton(&visual) {
      Ok(skeleton) => {
        let motions: HandsMotions = Self::read_motions(&skeleton);

        if !motions.is_empty() {
          return Some(motions);
        }

        String::from("its skeleton holds none")
      }
      Err(error) => error.to_string(),
    };

    section.push_key(
      HandsMotions::VISUAL_KEY,
      format!("'{visual}' plays no motion, so no weapon state is timed: {reason}"),
    );

    None
  }

  /// Returns the motions of `skeleton` by lowercase name. The engine also lowers library names, but looks a motion up
  /// by the name exactly as the config writes it.
  fn read_motions(skeleton: &AnimatedSkeleton) -> HandsMotions {
    HandsMotions::new(skeleton.list_motions().into_iter().filter_map(|name| {
      let name: String = name.to_lowercase();
      let info: AnimationClipInfo = skeleton.find_clip_info(&name)?;

      Some((name, Self::read_motion(info)))
    }))
  }

  /// Returns one hands motion for weapon timing, with the start of each mark interval in seconds.
  fn read_motion(info: AnimationClipInfo) -> HandsMotion {
    HandsMotion {
      length: info.length,
      speed: info.speed,
      is_stopped_at_end: info.is_stopped_at_end,
      marks: info.marks.into_iter().map(|mark| (mark.name, mark.start)).collect(),
    }
  }
}
