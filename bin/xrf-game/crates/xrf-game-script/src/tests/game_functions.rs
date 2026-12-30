//! Names and parameters of the native functions.

use xrf_collections::BTreeSet;
use xrf_game_definition::DefinitionShape;

use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::game_functions::GameFunctions;

#[test]
fn names_each_function_once_and_takes_only_plain_parameters() {
  let functions: Vec<GameFunctionDeclaration> = GameFunctions::list();
  let names: BTreeSet<&str> = functions.iter().map(|function| function.name).collect();

  assert_eq!(names.len(), functions.len());

  for function in functions {
    for parameter in &function.parameters.fields {
      assert!(
        matches!(
          parameter.shape,
          DefinitionShape::Value(_)
            | DefinitionShape::List(_)
            | DefinitionShape::NamedValues(_)
            | DefinitionShape::ReferenceValues { .. }
        ),
        "{} takes {}, which no call can write",
        function.name,
        parameter.name
      );
    }
  }
}
