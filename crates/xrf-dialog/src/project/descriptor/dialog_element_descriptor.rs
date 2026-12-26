use serde::{Deserialize, Serialize};

use crate::conversation::dialog_element::DialogElement;
use crate::conversation::dialog_element_kind::DialogElementKind;

/// Child element of a dialog or a phrase, as written.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DialogElementDescriptor {
  /// Element name as written, such as `give_info`.
  pub name: String,
  /// Meaning of the element to the engine.
  pub kind: DialogElementKind,
  /// Text content with entity references resolved.
  pub value: String,
}

impl From<&DialogElement> for DialogElementDescriptor {
  fn from(element: &DialogElement) -> Self {
    Self {
      name: element.get_name().to_owned(),
      kind: element.get_kind(),
      value: element.get_value().to_owned(),
    }
  }
}
