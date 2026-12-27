use xrf_game_expression::ExpressionValue;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_value::GameFunctionValue;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::function::game_condition::GameCondition;
use crate::function::game_value_query::GameValueQuery;

type Answer = dyn Fn(&GameQueryContext<'_>, Option<ObjectId>) -> Option<ExpressionValue<'static>> + Send + Sync;

/// Condition or value query with the parameters of one call.
pub(crate) struct GameFunctionCall {
  answer: Box<Answer>,
  /// What it reads that tells of its changes.
  read: Option<GameFunctionRead>,
}

impl GameFunctionCall {
  pub(crate) fn of_condition<F: GameCondition>(function: F) -> Self {
    Self {
      read: function.get_read(),
      answer: Box::new(move |context, entity| {
        let subject: F::Subject = F::Subject::from_entity(entity)?;

        Some(ExpressionValue::Boolean(function.holds(context, subject)))
      }),
    }
  }

  pub(crate) fn of_value<F: GameValueQuery>(function: F) -> Self {
    Self {
      read: function.get_read(),
      answer: Box::new(move |context, entity| {
        let subject: F::Subject = F::Subject::from_entity(entity)?;

        function.find(context, subject)?.to_expression_value()
      }),
    }
  }

  /// Returns what it reads that tells of its changes, if anything does.
  pub(crate) fn get_read(&self) -> Option<&GameFunctionRead> {
    self.read.as_ref()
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
