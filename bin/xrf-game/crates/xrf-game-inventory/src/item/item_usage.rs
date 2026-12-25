use xrf_game_contract::EffectKind;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::item::item_uses::ItemUses;

/// How an item is used up: how many uses it holds, what each does to its user and whether it is gone once spent. The
/// uses left are the item's condition times its uses, so a save, a spawn and the registry carry them as they carry any
/// condition.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
pub struct ItemUsage {
  /// Uses a new item holds.
  #[field(default = 1)]
  pub uses: ItemUses,
  /// Whether a spent item is gone, rather than kept empty.
  #[field(default = true)]
  pub is_removed_when_spent: bool,
  /// The sound a use makes, under `sounds`.
  pub sound: Option<String>,
  /// What a use puts on its user, in order.
  pub effects: Vec<DefinitionReference<EffectKind>>,
}

impl ItemUsage {
  /// What a condition may fall short of a whole use by and still count it, so float steps never lose one.
  const ROUNDING: f32 = 1e-4;

  /// Returns the uses an item of `condition` has left: the whole uses its share of them reaches, always one more where
  /// they are unlimited.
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

  /// Returns the uses left of `left` once one is taken.
  pub(crate) fn take_use(&self, left: u8) -> u8 {
    match self.uses {
      ItemUses::Limited(_) => left.saturating_sub(1),
      ItemUses::Unlimited => left,
    }
  }

  /// Returns the condition an item with `left` uses stands at.
  pub fn get_condition(&self, left: u8) -> f32 {
    match self.uses {
      ItemUses::Limited(uses) => f32::from(left.min(uses)) / f32::from(uses.max(1)),
      ItemUses::Unlimited => 1.0,
    }
  }
}
