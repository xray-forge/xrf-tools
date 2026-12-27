use xrf_game_objects::ObjectId;

use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_type::ExpressionType;
use crate::operand::expression_entity::ExpressionEntity;
use crate::values::expression_call::ExpressionCall;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Fact, entity or call whose value a term tests.
#[derive(Clone, Debug)]
pub(crate) enum ConditionOperand {
  /// Fact that holds no entity.
  Fact(ExpressionFact),
  Entity(ExpressionEntity),
  Call {
    call: ExpressionCall,
    /// Entity the function is asked of, `None` for a function about the world.
    entity: Option<ExpressionEntity>,
    r#type: ExpressionType,
  },
}

impl ConditionOperand {
  pub(crate) fn get_type(&self) -> ExpressionType {
    match self {
      Self::Fact(fact) => fact.r#type,
      Self::Entity(_) => ExpressionType::Entity,
      Self::Call { r#type, .. } => *r#type,
    }
  }

  /// Returns the entity it names, or asks its function of.
  pub(crate) fn get_entity(&self) -> Option<&ExpressionEntity> {
    match self {
      Self::Fact(_) => None,
      Self::Entity(entity) => Some(entity),
      Self::Call { entity, .. } => entity.as_ref(),
    }
  }

  /// Returns the value now, or `None` when there is none, as for a call on an entity that a fact does not hold.
  pub(crate) fn read<'a>(&self, context: &ExpressionContext<'a>) -> Option<ExpressionValue<'a>> {
    match self {
      Self::Fact(fact) => context.values.get(fact.id),
      Self::Entity(entity) => entity.find(context.values, &context.roles).map(ExpressionValue::Entity),
      Self::Call { call, entity: None, .. } => context.values.call(call, None),
      Self::Call {
        call,
        entity: Some(entity),
        ..
      } => {
        let entity: ObjectId = entity.find(context.values, &context.roles)?;

        context.values.call(call, Some(entity))
      }
    }
  }
}
