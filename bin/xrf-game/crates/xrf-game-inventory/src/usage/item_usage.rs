use serde::Serialize;
use xrf_game_contract::{EffectKind, SoundDefinitionKind};
use xrf_game_definition::{Definition, DefinitionReference};

use crate::usage::item_uses::ItemUses;

/// Use of an item: its number of uses, the effects of each, and whether a spent item is removed. The uses left are the
/// item's condition times its number of uses.
#[derive(Clone, Debug, Definition, Eq, PartialEq, Serialize)]
pub struct ItemUsage {
  /// Uses of a new item.
  #[field(default = 1)]
  pub uses: ItemUses,
  /// Whether a spent item is removed. Otherwise it is kept empty.
  #[field(default = true)]
  pub is_removed_when_spent: bool,
  /// Sound of a use.
  pub sound: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Effects of a use on the user, in order.
  pub effects: Vec<DefinitionReference<EffectKind>>,
}

impl ItemUsage {
  /// Excess over a whole use that is ignored, so a float error never adds one.
  const ROUNDING: f32 = 1e-4;

  /// Returns the uses an item of `condition` has left. A part of a use counts whole, and an item with unlimited uses
  /// always has one left.
  pub fn get_left(&self, condition: f32) -> u8 {
    let ItemUses::Limited(uses) = self.uses else {
      return 1;
    };
    let share: f32 = condition.clamp(0.0, 1.0) * f32::from(uses);

    (1..=uses)
      .rev()
      .find(|left| share > f32::from(*left - 1) + Self::ROUNDING)
      .unwrap_or(0)
  }

  /// Returns the uses left after one of `left` is taken.
  pub(crate) fn take_use(&self, left: u8) -> u8 {
    match self.uses {
      ItemUses::Limited(_) => left.saturating_sub(1),
      ItemUses::Unlimited => left,
    }
  }

  /// Returns the condition of an item with `left` uses.
  pub fn get_condition(&self, left: u8) -> f32 {
    match self.uses {
      ItemUses::Limited(uses) => f32::from(left.min(uses)) / f32::from(uses.max(1)),
      ItemUses::Unlimited => 1.0,
    }
  }
}
