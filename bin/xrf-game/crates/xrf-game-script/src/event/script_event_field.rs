use xrf_game_expression::{ExpressionField, ExpressionType};

use crate::value::script_object_type::ScriptObjectType;

/// Field of one of the game's own events.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScriptEventField {
  pub field: ExpressionField,
  /// Type of the object it holds, `None` for one that holds no object.
  pub object_type: Option<ScriptObjectType>,
}

impl ScriptEventField {
  /// Creates the field `name`, which always holds an object.
  pub(crate) fn of_object(name: &str, object_type: ScriptObjectType) -> Self {
    Self {
      field: ExpressionField::new(name, ExpressionType::Object),
      object_type: Some(object_type),
    }
  }

  /// Creates a field that holds no object.
  pub(crate) fn of_value(field: ExpressionField) -> Self {
    Self {
      field,
      object_type: None,
    }
  }
}
