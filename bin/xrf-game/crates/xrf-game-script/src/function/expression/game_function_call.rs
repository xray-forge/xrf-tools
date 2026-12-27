use xrf_game_expression::ExpressionValue;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_value::GameFunctionValue;
use crate::function::game_condition::GameCondition;
use crate::function::game_value_query::GameValueQuery;

type Answer = dyn Fn(&GameQueryContext<'_>, Option<ObjectId>) -> Option<ExpressionValue<'static>> + Send + Sync;

/// Condition or value query with the parameters of one call.
pub(crate) struct GameFunctionCall {
  answer: Box<Answer>,
}

impl GameFunctionCall {
  pub(crate) fn of_condition<F: GameCondition>(function: F) -> Self {
    Self {
      answer: Box::new(move |context, entity| {
        let subject: F::Subject = F::Subject::from_entity(entity)?;

        Some(ExpressionValue::Boolean(function.holds(context, subject)))
      }),
    }
  }

  pub(crate) fn of_value<F: GameValueQuery>(function: F) -> Self {
    Self {
      answer: Box::new(move |context, entity| {
        let subject: F::Subject = F::Subject::from_entity(entity)?;

        function.find(context, subject)?.to_expression_value()
      }),
    }
  }

  /// Returns the answer for `entity`, or `None` when there is none.
  pub(crate) fn answer(
    &self,
    context: &GameQueryContext<'_>,
    entity: Option<ObjectId>,
  ) -> Option<ExpressionValue<'static>> {
    (self.answer)(context, entity)
  }
}
