use xrf_game_definition::Definition;
use xrf_game_expression::{Condition, ExpressionField};

use crate::definition::fact_kind::FactKind;
use crate::value::fact_type::FactType;

/// Fact of the world: a named value that conditions read and actions write, kept by saves. One without fields is a flag
/// that starts false.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
#[definition(kind = FactKind)]
pub struct FactDefinition {
  /// Type of its value.
  #[field(default = "boolean")]
  pub r#type: FactType,
  /// Kind of the definitions it names, such as `item`; only for the type `definition`, which needs it.
  pub kind: Option<String>,
  /// Value it has until something changes it. Without one a boolean is false, an integer 0 and the others `none`.
  pub default: Option<String>,
}

impl FactDefinition {
  /// Checks that a condition can read a fact named `name`, already a definition's name.
  ///
  /// # Errors
  ///
  /// Returns the reason it cannot.
  pub fn check_name(name: &str) -> Result<(), String> {
    if name == ExpressionField::SUBJECT {
      return Err(format!(
        "a condition reads '{name}' as whom an event or a state machine is about: name the fact otherwise"
      ));
    }

    if Condition::is_fact_name(name) {
      Ok(())
    } else {
      Err(format!(
        "a condition reads '{name}' as a word of its own or a number: name the fact otherwise"
      ))
    }
  }
}
