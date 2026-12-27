use xrf_game_expression::ExpressionValue;
use xrf_game_objects::ObjectId;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_value::GameFunctionValue;
use crate::function::game_condition::GameCondition;
use crate::function::game_value_query::GameValueQuery;
use crate::function::world::in_state_condition::InStateCondition;

type Answer = dyn Fn(&GameQueryContext<'_>, Option<ObjectId>) -> Option<ExpressionValue<'static>> + Send + Sync;

/// Condition or value query with the parameters of one call.
pub(crate) struct GameFunctionCall {
  answer: Box<Answer>,
  /// State of a state machine it asks for.
  state: Option<InStateCondition>,
}

impl GameFunctionCall {
  pub(crate) fn of_condition<F: GameCondition>(function: F) -> Self {
    Self {
      state: function.get_state().cloned(),
      answer: Box::new(move |context, entity| {
        let subject: F::Subject = F::Subject::from_entity(entity)?;

        Some(ExpressionValue::Boolean(function.holds(context, subject)))
      }),
    }
  }

  pub(crate) fn of_value<F: GameValueQuery>(function: F) -> Self {
    Self {
      state: None,
      answer: Box::new(move |context, entity| {
        let subject: F::Subject = F::Subject::from_entity(entity)?;

        function.find(context, subject)?.to_expression_value()
      }),
    }
  }

  /// Returns the state of a state machine it asks for, if it asks for one.
  pub(crate) fn get_state(&self) -> Option<&InStateCondition> {
    self.state.as_ref()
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
