use xrf_collections::HashMap;

use crate::definition::hud_motion_definition::HudMotionDefinition;
use crate::hud::hands_motion::HandsMotion;
use crate::hud::hud_motion::HudMotion;

/// Motions of the first-person hands by name, which time every weapon state. They are read once at a new game.
#[derive(Clone, Debug, Default)]
pub struct HandsMotions {
  motions: HashMap<String, HandsMotion>,
}

impl HandsMotions {
  /// Section of the default hands (X-Ray's `player_hud::load_default`), and the key of their model.
  pub const DEFAULT_SECTION: &'static str = "actor_hud_05";
  pub const VISUAL_KEY: &'static str = "visual";

  /// Motion played in place of one the hands lack.
  pub(crate) const FALLBACK_MOTION: &'static str = "hand_idle_doun";

  /// Greatest number of a motion variant, from 1.
  const VARIANTS: u32 = 8;

  pub fn new(motions: impl IntoIterator<Item = (String, HandsMotion)>) -> Self {
    Self {
      motions: motions.into_iter().collect(),
    }
  }

  pub fn get(&self, name: &str) -> Option<&HandsMotion> {
    self.motions.get(name)
  }

  pub fn len(&self) -> usize {
    self.motions.len()
  }

  pub fn is_empty(&self) -> bool {
    self.motions.is_empty()
  }

  /// Returns the names that the variants of the motion `name` have, its own first.
  pub fn list_variants(name: &str) -> impl Iterator<Item = String> {
    std::iter::once(String::from(name)).chain((1..=Self::VARIANTS).map(move |index| format!("{name}{index}")))
  }

  /// Returns the variants of `defined` the hands hold, as X-Ray's `player_hud_motion_container::load` finds them.
  ///
  /// The first is its motion, or `hand_idle_doun` where the hands lack it, followed by the numbered variants.
  pub fn resolve(&self, defined: &HudMotionDefinition) -> Vec<HudMotion> {
    Self::list_variants(&defined.motion)
      .enumerate()
      .filter_map(|(index, name)| match self.motions.get(&name) {
        Some(motion) => Some((name, motion)),
        None if index == 0 => self
          .motions
          .get(Self::FALLBACK_MOTION)
          .map(|motion| (String::from(Self::FALLBACK_MOTION), motion)),
        None => None,
      })
      .map(|(name, motion)| Self::time(defined, name, motion))
      .collect()
  }

  /// Creates one variant with its timing, as X-Ray's `CHudItem::PlayHUDMotion`.
  ///
  /// A motion that holds at its end lasts its length over its own rate and the speed of `defined`, rounded to
  /// milliseconds, less the early end.
  fn time(defined: &HudMotionDefinition, name: String, motion: &HandsMotion) -> HudMotion {
    let rate: f32 = motion.speed * defined.speed;
    let duration: Option<u32> = (motion.is_stopped_at_end && rate > 0.0).then(|| {
      let length: f32 = (1000.0 * motion.length / rate + 0.5).floor();
      let early: f32 = defined.early_end * 1000.0;

      (length - early).max(0.0) as u32
    });

    HudMotion {
      item_motion: defined.item_motion.clone().unwrap_or_else(|| name.clone()),
      motion: name,
      speed: defined.speed,
      duration,
      marks: motion
        .marks
        .iter()
        .map(|(mark, time)| (mark.clone(), (time * 1000.0).max(0.0) as u32))
        .collect(),
    }
  }
}
