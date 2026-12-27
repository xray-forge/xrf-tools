use xrf_game_objects::ObjectId;

use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::expression_role::ExpressionRole;
use crate::values::expression_roles::ExpressionRoles;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

/// Entity as a text names it. An object's id is no such text, as it belongs to one game.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionEntity {
  Actor,
  /// Entity of this role in what the condition or the action is for.
  Role(ExpressionRole),
  /// Entity that the fact of this number holds.
  Fact(u32),
}

impl ExpressionEntity {
  const ACTOR: &'static str = "actor";

  /// Returns whether `text` always names an entity, so that no fact can have the name.
  pub(crate) fn is_word(text: &str) -> bool {
    text == Self::ACTOR || ExpressionRole::find(text).is_some()
  }

  /// Reads the entity that `text` names in `scope`.
  ///
  /// # Errors
  ///
  /// Returns the reason it names none, with the ways to write one.
  pub fn read(text: &str, scope: ExpressionScope<'_>) -> Result<Self, String> {
    if text == Self::ACTOR {
      return Ok(Self::Actor);
    }

    if let Some(role) = ExpressionRole::find(text) {
      return if scope.roles.contains(&role) {
        Ok(Self::Role(role))
      } else {
        Err(format!("there is no {text} here: {}", Self::describe_all(scope)))
      };
    }

    match scope.facts.find_fact(text) {
      Some(ExpressionFact {
        id,
        r#type: ExpressionType::Entity,
      }) => Ok(Self::Fact(id)),
      Some(_) => Err(format!(
        "the fact '{text}' holds no entity: {}",
        Self::describe_all(scope)
      )),
      None => {
        let advice: String = scope
          .facts
          .find_closest_fact(text)
          .filter(|closest| {
            scope
              .facts
              .find_fact(closest)
              .is_some_and(|fact| fact.r#type == ExpressionType::Entity)
          })
          .map(|closest| format!("; did you mean '{closest}'?"))
          .unwrap_or_default();

        Err(format!("'{text}' is no entity: {}{advice}", Self::describe_all(scope)))
      }
    }
  }

  /// Returns the entity now, or `None` when there is none.
  pub fn find(self, values: &dyn ExpressionValues, roles: &ExpressionRoles) -> Option<ObjectId> {
    match self {
      Self::Actor => values.get_actor(),
      Self::Role(role) => roles.get(role),
      Self::Fact(fact) => match values.get(fact) {
        Some(ExpressionValue::Entity(entity)) => Some(entity),
        _ => None,
      },
    }
  }

  /// Returns the ways to write an entity in `scope`, as advice.
  pub(crate) fn describe_all(scope: ExpressionScope<'_>) -> String {
    format!("write {} or a fact that holds one", Self::list_words(scope))
  }

  /// Returns the words that name an entity in `scope`, quoted: `'subject', 'actor'`.
  pub(crate) fn list_words(scope: ExpressionScope<'_>) -> String {
    scope
      .roles
      .iter()
      .map(|role| role.get_name())
      .chain([Self::ACTOR])
      .map(|word| format!("'{word}'"))
      .collect::<Vec<String>>()
      .join(", ")
  }
}
