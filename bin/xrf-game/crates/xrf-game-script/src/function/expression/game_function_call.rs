use std::any::Any;
use std::sync::Arc;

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
  /// Name of the function.
  name: &'static str,
  /// The function's struct, which holds the parameters.
  function: Arc<dyn Any + Send + Sync>,
  answer: Box<Answer>,
  read: GameFunctionRead,
}

impl GameFunctionCall {
  pub(crate) fn of_condition<F: GameCondition>(function: F) -> Self {
    let function: Arc<F> = Arc::new(function);

    Self {
      name: F::NAME,
      function: Arc::clone(&function) as Arc<dyn Any + Send + Sync>,
      read: function.get_read(),
      answer: Box::new(move |context, object| {
        let subject: F::Subject = F::Subject::from_object(object)?;

        Some(ExpressionValue::Boolean(function.holds(context, subject)))
      }),
    }
  }

  pub(crate) fn of_value<F: GameValueQuery>(function: F) -> Self {
    let function: Arc<F> = Arc::new(function);

    Self {
      name: F::NAME,
      function: Arc::clone(&function) as Arc<dyn Any + Send + Sync>,
      read: function.get_read(),
      answer: Box::new(move |context, object| {
        let subject: F::Subject = F::Subject::from_object(object)?;

        function.find(context, subject)?.to_expression_value()
      }),
    }
  }

  pub(crate) fn get_name(&self) -> &'static str {
    self.name
  }

  /// Returns the function with its parameters, or `None` when it is no `F`.
  pub(crate) fn get_function<F: Any>(&self) -> Option<&F> {
    self.function.downcast_ref()
  }

  /// Returns what its answer depends on.
  pub(crate) fn get_read(&self) -> &GameFunctionRead {
    &self.read
  }

  /// Returns the answer for `object`, or `None` when there is none.
  pub(crate) fn answer(
    &self,
    context: &GameQueryContext<'_>,
    object: Option<ObjectId>,
  ) -> Option<ExpressionValue<'static>> {
    (self.answer)(context, object)
  }
}
