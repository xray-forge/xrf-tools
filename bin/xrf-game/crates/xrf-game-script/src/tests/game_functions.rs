//! Names and parameters of the native functions.

use xrf_collections::BTreeSet;
use xrf_game_definition::{DefinitionFields, DefinitionPart, DefinitionShape};

use crate::function::action::game_action_call::GameActionCall;
use crate::function::action::game_action_name::GameActionName;
use crate::function::declaration::game_function_declaration::GameFunctionDeclaration;
use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;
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

#[test]
fn an_action_takes_the_entity_it_needs_first_and_one_it_may_have_by_name() {
  let calls = GameActionCall::describe().find_calls().expect("calls");

  for function in GameActionName::list() {
    let mut fields: DefinitionFields = DefinitionFields::default();

    fields.set("action", function.name);
    fields.set("entity", "guide");

    let call: Option<String> = calls.write(fields.iter());

    match function.subject {
      GameFunctionSubjectKind::None => {}
      GameFunctionSubjectKind::Entity => assert_eq!(call, Some(format!("{}(guide)", function.name))),
      GameFunctionSubjectKind::OptionalEntity => {
        assert_eq!(call, Some(format!("{}(entity = guide)", function.name)));
      }
    }
  }
}
