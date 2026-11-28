/// The specific character picked for a trader, with the rank and reputation it takes
/// (`CSE_ALifeTraderAbstract::set_specific_character`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObjectCharacter {
  /// The character's id.
  pub id: String,
  /// The trader's rank from now on, none where neither its spawn nor its character gives one.
  pub rank: Option<i32>,
  /// The trader's reputation from now on, none where neither its spawn nor its character gives one.
  pub reputation: Option<i32>,
}
