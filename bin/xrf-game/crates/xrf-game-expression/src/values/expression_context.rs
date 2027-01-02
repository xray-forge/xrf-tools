use xrf_random::{RandomAddress, RandomStream};

use crate::values::expression_fields::ExpressionFields;
use crate::values::expression_values::ExpressionValues;

/// Values and draw of one evaluation.
#[derive(Clone)]
pub struct ExpressionContext<'a> {
  pub values: &'a dyn ExpressionValues,
  /// Values of what the condition is evaluated for.
  pub fields: ExpressionFields,
  /// Seed of the game, for `chance`.
  pub seed: u64,
  /// Address of the evaluation's one draw. Evaluations that should draw apart need different addresses.
  pub address: RandomAddress,
}

impl ExpressionContext<'_> {
  /// Returns the number in `[0, 1)` that every `chance` of the evaluation compares, the same at each call.
  pub(crate) fn draw(&self) -> f64 {
    RandomStream::new(self.seed, self.address).next_f64()
  }
}
