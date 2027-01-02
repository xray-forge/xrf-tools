use crate::operand::expression_object::ExpressionObject;
use crate::values::expression_call::ExpressionCall;

/// Call of a function in a condition.
#[derive(Clone, Copy, Debug)]
pub struct ConditionCall<'c> {
  pub call: &'c ExpressionCall,
  /// Object it is asked of, if the call names one.
  pub object: Option<&'c ExpressionObject>,
}
