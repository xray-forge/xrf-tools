use crate::input::game_input_action::GameInputAction;

/// Action of a bound key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum GameBoundAction {
  /// Action that the game has itself.
  BuiltIn(GameInputAction),
  /// Takes in hand the item of the next of the slots, by name, or puts it away.
  Slots(Vec<String>),
}

impl GameBoundAction {
  /// Returns the completion hint.
  pub(crate) fn get_title(&self) -> String {
    match self {
      Self::BuiltIn(action) => String::from(action.get_title()),
      Self::Slots(slots) => format!("takes the item of {} in hand or puts it away", slots.join(" or ")),
    }
  }
}
