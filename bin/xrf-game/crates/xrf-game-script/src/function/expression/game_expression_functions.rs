use xrf_definition::DefinitionNames;
use xrf_game_definition::DefinitionArguments;
use xrf_game_expression::{
  ExpressionArgumentError, ExpressionCall, ExpressionFunction, ExpressionFunctions, ExpressionObjectArgument,
  ExpressionScope,
};
use xrf_text::EditDistance;

use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::declaration::game_function_kind::GameFunctionKind;
use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;
use crate::function::expression::game_function_binding::GameFunctionBinding;
use crate::function::game_functions::GameFunctions;

/// Native functions as conditions call them.
pub struct GameExpressionFunctions<'a> {
  functions: Vec<GameFunctionDeclaration>,
  /// Definitions the arguments may name.
  names: &'a DefinitionNames,
}

impl<'a> GameExpressionFunctions<'a> {
  /// Lists the functions, whose arguments may name the definitions of `names`.
  pub fn new(names: &'a DefinitionNames) -> Self {
    Self {
      functions: GameFunctions::list(),
      names,
    }
  }

  /// Returns the declaration of `name` and the way to call it.
  ///
  /// # Errors
  ///
  /// Returns the reason a condition cannot call it.
  fn find_binding(&self, name: &str) -> Result<(&GameFunctionDeclaration, GameFunctionBinding), String> {
    let Some(function) = self.functions.iter().find(|function| function.name == name) else {
      let callable = self
        .functions
        .iter()
        .filter(|function| function.binding.is_some())
        .map(|function| function.name);

      return Err(match EditDistance::find_closest(name, callable) {
        Some(closest) => format!("'{name}' is no function; did you mean '{closest}'?"),
        None => format!("'{name}' is no function"),
      });
    };

    match function.binding {
      Some(binding) => Ok((function, binding)),
      None if function.kind == GameFunctionKind::Action => {
        Err(format!("'{name}' changes the game, which a condition only reads"))
      }
      None => Err(format!("'{name}' answers what no condition compares")),
    }
  }
}

impl ExpressionFunctions for GameExpressionFunctions<'_> {
  fn find(&self, name: &str) -> Result<ExpressionFunction, String> {
    let (function, binding) = self.find_binding(name)?;

    Ok(ExpressionFunction {
      r#type: binding.r#type,
      object: match function.subject {
        GameFunctionSubjectKind::None => ExpressionObjectArgument::None,
        GameFunctionSubjectKind::Object => ExpressionObjectArgument::Required,
        GameFunctionSubjectKind::OptionalObject => ExpressionObjectArgument::Optional {
          parameters: function.parameters.fields.len(),
        },
      },
    })
  }

  fn bind(
    &self,
    name: &str,
    arguments: &[&str],
    scope: ExpressionScope<'_>,
  ) -> Result<ExpressionCall, Vec<ExpressionArgumentError>> {
    let (_, binding) = self
      .find_binding(name)
      .map_err(|message| vec![ExpressionArgumentError { argument: 0, message }])?;

    (binding.bind)(DefinitionArguments { texts: arguments }, self.names, scope)
      .map(ExpressionCall::new)
      .map_err(|issues| {
        issues
          .into_iter()
          .map(|issue| ExpressionArgumentError {
            argument: issue.argument,
            message: issue.message,
          })
          .collect()
      })
  }
}
