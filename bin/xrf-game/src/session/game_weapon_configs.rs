use std::sync::Arc;
use std::time::Instant;

use xrf_game_config::{ConfigIssues, ConfigReader, ConfigSource};
use xrf_game_weapons::{HandsMotion, HandsMotions, WeaponConfigs};
use xrf_visual::{AnimatedSkeleton, AnimationClipInfo};
use xrf_world::WorldLevelSource;

use crate::host::game_configs::GameConfigs;
use crate::visual::game_hands::GameHands;

/// Reads the firearms a new game runs from the tree's configs, their hud motions timed by the motions of the hands
/// `[actor_hud_05]` draws, as `player_hud::load_default` loads them, and those hands as the first-person view draws them.
pub(crate) struct GameWeaponConfigs;

impl GameWeaponConfigs {
  /// The hands' keys naming a bone a weapon hangs from.
  const ANCHOR_PREFIX: &'static str = "ancor_";

  /// Reads every firearm section of `configs` with the hands' motions `source` reads, and the hands; firearms keep no
  /// timed motion where the hands do not read, each state then lasting the missing motion's time.
  pub(crate) fn read(configs: &GameConfigs, source: &dyn WorldLevelSource) -> (WeaponConfigs, GameHands) {
    let started: Instant = Instant::now();
    let hands: GameHands = Self::read_hands(configs);
    let motions: HandsMotions = Self::read_motions(&hands, source);
    let weapons: WeaponConfigs = WeaponConfigs::read(configs.get_system(), &motions);

    log::info!("Weapons read in {:.1?}", started.elapsed());

    (weapons, hands)
  }

  /// The hands' model and their anchor bones in key order, as `player_hud::load` walks its section's lines.
  fn read_hands(configs: &GameConfigs) -> GameHands {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let hands: GameHands = configs
      .get_system()
      .require_section(HandsMotions::DEFAULT_SECTION, &mut issues)
      .map(|mut section| Self::read_hands_section(&mut section))
      .unwrap_or_default();

    for issue in &issues {
      log::warn!("Weapon hands: {issue}");
    }

    hands
  }

  fn read_hands_section(section: &mut ConfigReader<'_, '_>) -> GameHands {
    // The keys come sorted, as an ini section holds its lines.
    GameHands {
      anchors: section
        .get_keys()
        .into_iter()
        .filter(|key| key.starts_with(Self::ANCHOR_PREFIX))
        .filter_map(|key| section.get_text(key))
        .map(Arc::from)
        .collect(),
      visual: section.require::<String>(HandsMotions::VISUAL_KEY).map(Arc::from),
    }
  }

  fn read_motions(hands: &GameHands, source: &dyn WorldLevelSource) -> HandsMotions {
    let Some(visual) = hands.visual.as_deref() else {
      return HandsMotions::default();
    };
    let skeleton: Arc<AnimatedSkeleton> = match source.read_animations(visual) {
      Ok(skeleton) => skeleton,
      Err(error) => {
        log::warn!("Weapon hands '{visual}' play no motion, so no weapon state is timed: {error}");

        return HandsMotions::default();
      }
    };

    HandsMotions::new(skeleton.list_motions().into_iter().filter_map(|name| {
      let info: AnimationClipInfo = skeleton.find_clip_info(name)?;

      Some((String::from(name), Self::read_motion(info)))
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
