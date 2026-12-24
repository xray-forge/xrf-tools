use xrf_collections::HashMap;

use crate::hud::hands_motion::HandsMotion;
use crate::hud::hud_motion::HudMotion;
use crate::hud::hud_motion_alias::HudMotionAlias;

/// The first-person hands' motions by name, which time every weapon state: the hands `[actor_hud_05]` draws by default
/// (`player_hud::load_default`), read once at a new game.
#[derive(Clone, Debug, Default)]
pub struct HandsMotions {
  motions: HashMap<String, HandsMotion>,
}

impl HandsMotions {
  /// The hands' section without an outfit naming its own, and the key naming their model.
  pub const DEFAULT_SECTION: &'static str = "actor_hud_05";
  pub const VISUAL_KEY: &'static str = "visual";

  /// The motion an alias whose base the hands lack plays instead.
  pub(crate) const FALLBACK_MOTION: &'static str = "hand_idle_doun";

  /// Numbered variants an alias may add to its base, 1 to 8.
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

  /// The variants of `alias` the hands hold, as `player_hud_motion_container::load` finds them: its base, else
  /// `hand_idle_doun`, then each numbered variant there is.
  pub fn resolve(&self, alias: &HudMotionAlias) -> Vec<HudMotion> {
    (0..=Self::VARIANTS)
      .filter_map(|index| {
        let name: String = if index == 0 {
          alias.base.clone()
        } else {
          format!("{}{index}", alias.base)
        };

        match self.motions.get(&name) {
          Some(motion) => Some((name, motion)),
          None if index == 0 => self
            .motions
            .get(Self::FALLBACK_MOTION)
            .map(|motion| (String::from(Self::FALLBACK_MOTION), motion)),
          None => None,
        }
      })
      .map(|(name, motion)| Self::time(alias, name, motion))
      .collect()
  }

  /// Times one variant as `CHudItem::PlayHUDMotion` does: a motion holding at its end lasts its length over its own and
  /// the alias's rate, rounded to milliseconds, less the alias's early end.
  fn time(alias: &HudMotionAlias, name: String, motion: &HandsMotion) -> HudMotion {
    let speed: f32 = alias.get_speed(1.0);
    let rate: f32 = motion.speed * speed;
    let duration: Option<u32> = (motion.is_stopped_at_end && rate > 0.0).then(|| {
      let length: f32 = (1000.0 * motion.length / rate + 0.5).floor();
      let early: f32 = alias.end * 1000.0;

      (length - early).max(0.0) as u32
    });

    HudMotion {
      item_motion: alias.item.clone().unwrap_or_else(|| name.clone()),
      motion: name,
      speed,
      duration,
      marks: motion
        .marks
        .iter()
        .map(|(mark, time)| (mark.clone(), (time * 1000.0).max(0.0) as u32))
        .collect(),
    }
  }
}
