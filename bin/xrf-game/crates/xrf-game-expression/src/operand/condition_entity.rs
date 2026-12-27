use xrf_game_objects::ObjectId;

use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Entity a function is asked of.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ConditionEntity {
  Actor,
  /// Entity the condition is evaluated for.
  Subject,
  /// Entity this fact holds.
  Fact(u32),
}

impl ConditionEntity {
  pub(crate) const ACTOR: &'static str = "actor";

  pub(crate) const SUBJECT: &'static str = "subject";

  /// Returns the entity, or `None` when a fact holds none.
  pub(crate) fn find(self, context: &ExpressionContext<'_>) -> Option<ObjectId> {
    match self {
      Self::Actor => context.values.get_actor(),
      Self::Subject => context.subject,
      Self::Fact(fact) => match context.values.get(fact) {
        Some(ExpressionValue::Entity(entity)) => Some(entity),
        _ => None,
      },
    }
  }
}
