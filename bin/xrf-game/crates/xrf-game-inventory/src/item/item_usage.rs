use xrf_game_config::ConfigReader;

/// How an eatable item is used, as `CEatableItem::Load` reads it: how many uses it holds, whether it is gone once
/// spent, and the sound its use makes (`use_sound`, which `CActorCondition::ApplyInfluence` plays). The uses left are
/// the item's condition times its uses, so a save, a spawn and the registry carry them as they carry any condition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemUsage {
  /// Uses a new item holds (`max_uses`, else `eat_portions_num`, else 1); `UNLIMITED` is never spent.
  pub uses: u8,
  /// Whether a spent item is released (`remove_after_use`).
  pub is_removed_when_spent: bool,
  /// The sound its use makes, relative to `sounds\`.
  pub sound: Option<String>,
}

impl ItemUsage {
  /// Uses that never run out, `UseBy`'s `u8(-1)`.
  pub const UNLIMITED: u8 = u8::MAX;

  /// What a condition may fall short of a whole use by and still count it, so float steps never lose one.
  const ROUNDING: f32 = 1e-4;

  /// Reads an eatable section: `max_uses` as X-Ray reads it, else Shadow of Chernobyl's `eat_portions_num` that trees
  /// such as xrf-engine's still give, each held to `0..=255`.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let uses: i32 = match section.read::<i32>("max_uses") {
      Some(uses) => uses,
      None => section.read_or("eat_portions_num", 1),
    };

    Self {
      uses: u8::try_from(uses.max(0)).unwrap_or(u8::MAX),
      is_removed_when_spent: section.read_or("remove_after_use", true),
      sound: section.get_text("use_sound").map(|sound| String::from(sound.trim())),
    }
  }

  /// Returns the uses an item of `condition` has left: the whole uses its share of them reaches.
  pub fn get_left(&self, condition: f32) -> u8 {
    if self.uses == Self::UNLIMITED {
      return Self::UNLIMITED;
    }

    let share: f32 = condition.clamp(0.0, 1.0) * f32::from(self.uses);

    (1..=self.uses)
      .rev()
      .find(|left| share > f32::from(*left - 1) + Self::ROUNDING)
      .unwrap_or(0)
  }

  /// Returns the condition an item with `left` uses stands at.
  pub fn get_condition(&self, left: u8) -> f32 {
    if self.uses == 0 || self.uses == Self::UNLIMITED {
      return if left > 0 { 1.0 } else { 0.0 };
    }

    f32::from(left.min(self.uses)) / f32::from(self.uses)
  }
}
