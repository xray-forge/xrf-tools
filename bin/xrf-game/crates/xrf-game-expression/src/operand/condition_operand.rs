use xrf_game_objects::ObjectId;

use crate::names::expression_type::ExpressionType;
use crate::operand::expression_object::ExpressionObject;
use crate::operand::expression_read::ExpressionRead;
use crate::values::expression_call::ExpressionCall;
use crate::values::expression_context::ExpressionContext;
use crate::values::expression_value::ExpressionValue;

/// Value or call that a term tests.
#[derive(Clone, Debug)]
pub(crate) enum ConditionOperand {
  Read(ExpressionRead),
  Call {
    call: ExpressionCall,
    /// Object the function is asked of, `None` for a function about the world.
    object: Option<ExpressionObject>,
    r#type: ExpressionType,
  },
}

impl ConditionOperand {
  pub(crate) fn get_type(&self) -> ExpressionType {
    match self {
      Self::Read(read) => read.get_type(),
      Self::Call { r#type, .. } => *r#type,
    }
  }

  /// Returns the object it names, or asks its function of.
  pub(crate) fn get_object(&self) -> Option<&ExpressionObject> {
    match self {
      Self::Read(read) => read.get_object(),
      Self::Call { object, .. } => object.as_ref(),
    }
  }

  /// Returns the field of the event that it reads, if it reads one.
  pub(crate) fn get_field(&self) -> Option<&str> {
    match self {
      Self::Read(read) => read.get_field(),
      Self::Call { object, .. } => object.as_ref()?.get_field(),
    }
  }

  /// Returns whether it reads what a quest was started with, or asks a function of an object among that.
  pub(crate) fn is_parameter(&self) -> bool {
    match self {
      Self::Read(read) => read.is_parameter(),
      Self::Call { object, .. } => matches!(object, Some(ExpressionObject::Parameter(_))),
    }
  }

  /// Returns the number of the fact that it reads, if it reads one.
  pub(crate) fn get_fact(&self) -> Option<u32> {
    match self {
      Self::Read(read) => read.get_fact(),
      Self::Call { object, .. } => object.as_ref()?.get_fact(),
    }
  }

  /// Returns the value now, or `None` when there is none, as for a call on an object that a fact does not hold.
  pub(crate) fn read<'a>(&self, context: &'a ExpressionContext<'_>) -> Option<ExpressionValue<'a>> {
    match self {
      Self::Read(read) => read.find(context.values, &context.fields),
      Self::Call { call, object: None, .. } => context.values.call(call, None),
      Self::Call {
        call,
        object: Some(object),
        ..
      } => {
        let object: ObjectId = object.find(context.values, &context.fields)?;

        context.values.call(call, Some(object))
      }
    }
  }
}
