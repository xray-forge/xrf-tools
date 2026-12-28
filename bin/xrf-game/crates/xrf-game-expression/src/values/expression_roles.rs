use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

use crate::operand::expression_role::ExpressionRole;
use crate::values::expression_role_entity::ExpressionRoleEntity;

/// Entities by their role in one evaluation. A role that nobody has is left out, as after a death without a killer. A
/// clone shares them.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExpressionRoles(Arc<[ExpressionRoleEntity]>);

impl ExpressionRoles {
  /// Returns the entity of the role named `name`.
  pub fn get(&self, name: &str) -> Option<ObjectId> {
    self
      .iter()
      .find(|given| given.role.get_name() == name)
      .map(|given| given.entity)
  }

  /// Returns whom or what the event is about, if it says.
  pub fn get_subject(&self) -> Option<ObjectId> {
    self.get(ExpressionRole::SUBJECT)
  }

  /// Returns the roles with `entity` as the subject, in place of any other.
  pub fn with_subject(&self, entity: ObjectId) -> Self {
    if self.get_subject() == Some(entity) {
      return self.clone();
    }

    let subject: ExpressionRoleEntity = ExpressionRoleEntity {
      role: ExpressionRole::new(ExpressionRole::SUBJECT),
      entity,
    };

    [subject].into_iter().chain(self.iter_others().cloned()).collect()
  }

  /// Returns the roles but the subject.
  pub fn without_subject(&self) -> Self {
    self.iter_others().cloned().collect()
  }

  /// Returns each role that an entity has, with the entity.
  pub fn iter(&self) -> impl Iterator<Item = &ExpressionRoleEntity> {
    self.0.iter()
  }

  fn iter_others(&self) -> impl Iterator<Item = &ExpressionRoleEntity> {
    self
      .iter()
      .filter(|given| given.role.get_name() != ExpressionRole::SUBJECT)
  }
}

impl StateSerialize for ExpressionRoles {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.to_vec().write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    Vec::<ExpressionRoleEntity>::read(reader).map(Self::from_iter)
  }
}

impl FromIterator<ExpressionRoleEntity> for ExpressionRoles {
  fn from_iter<I: IntoIterator<Item = ExpressionRoleEntity>>(given: I) -> Self {
    Self(given.into_iter().collect())
  }
}
