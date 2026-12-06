/// One `anm_*` line of a hud section, as `player_hud_motion_container::load` splits it: the hands' motion, the weapon
/// model's, and a rate and an early end of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct HudMotionAlias {
  /// The hands' motion; its variants add 1 to 8 (`hand_reload`, `hand_reload1`, ...).
  pub base: String,
  /// The weapon model's motion, else the variant the hands play.
  pub item: Option<String>,
  /// The rate it plays at, 0 for its own.
  pub speed: f32,
  /// Seconds before its end the weapon takes it as ended.
  pub end: f32,
}

impl HudMotionAlias {
  /// Splits a line's comma items; `None` for one naming no motion.
  pub fn parse(value: &str) -> Option<Self> {
    let items: Vec<&str> = value.split(',').map(str::trim).collect();
    let base: &str = items.first().copied().filter(|base| !base.is_empty())?;
    let parse_number = |index: usize| -> f32 {
      items
        .get(index)
        .and_then(|item| item.parse::<f32>().ok())
        .unwrap_or(0.0)
    };

    Some(Self {
      base: String::from(base),
      item: items
        .get(1)
        .filter(|item| !item.is_empty() && **item != base)
        .map(|item| String::from(*item)),
      speed: parse_number(2),
      end: parse_number(3),
    })
  }

  /// The rate a motion asked at `speed` plays at: the line's own where the caller asks 1 and the line gives one, as
  /// `attachable_hud_item::anim_play` has it.
  pub fn get_speed(&self, speed: f32) -> f32 {
    if speed == 1.0 && self.speed != 0.0 {
      self.speed
    } else {
      speed
    }
  }
}
