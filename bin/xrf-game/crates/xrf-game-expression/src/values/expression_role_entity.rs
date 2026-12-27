use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::operand::expression_role::ExpressionRole;

/// Entity that has a role.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct ExpressionRoleEntity {
  #[state(required)]
  pub role: ExpressionRole,
  #[state(required)]
  pub entity: ObjectId,
}
