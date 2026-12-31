use xrf_game_expression::{ExpressionRole, ExpressionRoleEntity, ExpressionRoles};
use xrf_game_objects::ObjectId;

use crate::event::event_error::EventError;
use crate::event::script_event_kind::ScriptEventKind;

/// Event that rules and state machines can wait for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclaredEvent {
  pub name: String,
  /// Parts that entities play in it, in the order declared.
  pub roles: Vec<ExpressionRole>,
  /// Event of the game that tells it, or `None` for an event that actions emit.
  pub native: Option<ScriptEventKind>,
}

impl DeclaredEvent {
  /// Returns the entity that `find` has for each role by its name, in the order declared.
  pub fn give_roles(&self, find: impl Fn(&str) -> Option<ObjectId>) -> ExpressionRoles {
    self
      .roles
      .iter()
      .filter_map(|role| {
        Some(ExpressionRoleEntity {
          role: role.clone(),
          entity: find(role.get_name())?,
        })
      })
      .collect()
  }

  /// Checks that it has each of the roles `names`.
  ///
  /// # Errors
  ///
  /// Returns an error for the first it does not have.
  pub(crate) fn ensure_roles<'n>(&self, names: impl IntoIterator<Item = &'n String>) -> Result<(), EventError> {
    match names
      .into_iter()
      .find(|name| !self.roles.iter().any(|role| role.get_name() == name.as_str()))
    {
      Some(role) => Err(EventError::RoleNotFound {
        event: self.name.clone(),
        role: role.clone(),
        roles: self.describe_roles(),
      }),
      None => Ok(()),
    }
  }

  /// Returns whether it is about somebody or something.
  pub(crate) fn has_subject(&self) -> bool {
    self.roles.iter().any(|role| role.get_name() == ExpressionRole::SUBJECT)
  }

  /// Describes its roles, quoted: `'subject', 'killer'`; `none` without any.
  pub fn describe_roles(&self) -> String {
    if self.roles.is_empty() {
      return String::from("none");
    }

    self
      .roles
      .iter()
      .map(|role| format!("'{}'", role.get_name()))
      .collect::<Vec<String>>()
      .join(", ")
  }
}
