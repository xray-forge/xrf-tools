use xrf_game_expression::ExpressionFields;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::logic::state_machine::declared::state_machine_id::StateMachineId;

/// State machine as it runs for one subject, or for none.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, StateSerialize)]
pub struct StateMachineInstanceId {
  #[state(required)]
  pub state_machine: StateMachineId,
  /// Object it runs for; `None` for a state machine that runs for none.
  pub subject: Option<ObjectId>,
  /// Number of a quest started with parameters, among all that a game has started; `None` for what runs once.
  pub number: Option<u32>,
}

impl StateMachineInstanceId {
  /// Returns `name`, that of its definition, with its number: `bring_item#12`.
  pub fn write_name(self, name: &str) -> String {
    match self.number {
      Some(number) => Self::write_numbered(name, number),
      None => String::from(name),
    }
  }

  /// Returns the name of the quest `number` of those started of the definition `name`: `bring_item#12`.
  pub(crate) fn write_numbered(name: &str, number: u32) -> String {
    format!("{name}#{number}")
  }

  /// Returns the name and the number of `text`, as [`write_name`](Self::write_name) writes them.
  pub fn split_name(text: &str) -> (&str, Option<u32>) {
    text
      .split_once('#')
      .and_then(|(name, number)| Some((name, Some(number.parse().ok()?))))
      .unwrap_or((text, None))
  }

  /// Returns what its conditions and actions may read whatever woke them, but for the values it was started with.
  pub fn to_fields(self) -> ExpressionFields {
    let fields: ExpressionFields = ExpressionFields::default();

    match self.subject {
      Some(subject) => fields.with_subject(subject),
      None => fields,
    }
  }
}
