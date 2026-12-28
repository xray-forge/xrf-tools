use crate::operand::expression_entity::ExpressionEntity;
use crate::values::expression_call::ExpressionCall;

/// Call of a function in a condition.
#[derive(Clone, Copy, Debug)]
pub struct ConditionCall<'c> {
  pub call: &'c ExpressionCall,
  /// Entity it is asked of, if the call names one.
  pub entity: Option<&'c ExpressionEntity>,
}
