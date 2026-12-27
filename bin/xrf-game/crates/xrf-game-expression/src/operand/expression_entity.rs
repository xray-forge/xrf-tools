use xrf_game_objects::ObjectId;

use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

/// Entity a function is asked of, as a text names it. An object's id is no such text, as it belongs to one game.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionEntity {
  Actor,
  /// Entity the condition or the action is for.
  Subject,
  /// Entity that the fact of this number holds.
  Fact(u32),
}

impl ExpressionEntity {
  pub(crate) const ACTOR: &'static str = "actor";

  pub(crate) const SUBJECT: &'static str = "subject";

  /// Reads the entity that `text` names in `scope`.
  ///
  /// # Errors
  ///
  /// Returns the reason it names none, with the ways to write one.
  pub fn read(text: &str, scope: ExpressionScope<'_>) -> Result<Self, String> {
    match text {
      Self::ACTOR => Ok(Self::Actor),
      Self::SUBJECT if scope.has_subject => Ok(Self::Subject),
      Self::SUBJECT => Err(format!("there is no subject here: {}", Self::describe_all(scope))),
      name => match scope.facts.find_fact(name) {
        Some(ExpressionFact {
          id,
          r#type: ExpressionType::Entity,
        }) => Ok(Self::Fact(id)),
        Some(_) => Err(format!(
          "the fact '{name}' holds no entity: {}",
          Self::describe_all(scope)
        )),
        None => {
          let advice: String = scope
            .facts
            .find_closest_fact(name)
            .filter(|closest| {
              scope
                .facts
                .find_fact(closest)
                .is_some_and(|fact| fact.r#type == ExpressionType::Entity)
            })
            .map(|closest| format!("; did you mean '{closest}'?"))
            .unwrap_or_default();

          Err(format!("'{name}' is no entity: {}{advice}", Self::describe_all(scope)))
        }
      },
    }
  }

  /// Returns the entity now, for `subject`, or `None` when there is none.
  pub fn find(self, values: &dyn ExpressionValues, subject: Option<ObjectId>) -> Option<ObjectId> {
    match self {
      Self::Actor => values.get_actor(),
      Self::Subject => subject,
      Self::Fact(fact) => match values.get(fact) {
        Some(ExpressionValue::Entity(entity)) => Some(entity),
        _ => None,
      },
    }
  }

  /// Returns the ways to write an entity in `scope`, as advice.
  pub(crate) fn describe_all(scope: ExpressionScope<'_>) -> &'static str {
    if scope.has_subject {
      "write 'subject', 'actor' or a fact that holds one"
    } else {
      "write 'actor' or a fact that holds one"
    }
  }
}
