use crate::record::object_visual::ObjectVisual;

/// Specific character picked for a trader, with its rank, reputation and visual
/// (`CSE_ALifeTraderAbstract::set_specific_character`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjectCharacter {
  /// Character id.
  pub id: String,
  /// Trader rank from now on; `None` when neither spawn nor character sets one.
  pub rank: Option<i32>,
  /// Trader reputation from now on; `None` when neither spawn nor character sets one.
  pub reputation: Option<i32>,
  /// The trader's visual from now on; `None` for a character naming none, which keeps the one it had.
  pub visual: Option<ObjectVisual>,
}
