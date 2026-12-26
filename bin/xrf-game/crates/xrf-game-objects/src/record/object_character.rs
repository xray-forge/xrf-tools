use crate::record::object_visual::ObjectVisual;

/// Specific character picked for a trader, with its rank, reputation and visual
/// (`CSE_ALifeTraderAbstract::set_specific_character`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjectCharacter {
  /// Character id.
  pub id: String,
  /// New trader rank; `None` when neither spawn nor character sets one.
  pub rank: Option<i32>,
  /// New trader reputation; `None` when neither spawn nor character sets one.
  pub reputation: Option<i32>,
  /// New trader visual; `None` keeps the old one.
  pub visual: Option<ObjectVisual>,
}
