use serde::{Deserialize, Serialize};

use crate::manifest::extern_callable::ExternCallable;
use crate::manifest::extern_documentation::ExternDocumentation;
use crate::manifest::extern_value::ExternValue;

/// Exported callable or value, serialized as the tracked `extern.json` holds it.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ExternExport {
  Callable(ExternCallable),
  Value(ExternValue),
}

impl ExternExport {
  /// Returns the path of the declaring source, relative to the declarations root.
  pub fn get_source(&self) -> &str {
    match self {
      Self::Callable(value) => &value.source,
      Self::Value(value) => &value.source,
    }
  }

  /// Returns the documentation from its JSDoc, if any.
  pub fn get_documentation(&self) -> Option<&ExternDocumentation> {
    match self {
      Self::Callable(value) => value.doc.as_ref(),
      Self::Value(value) => value.doc.as_ref(),
    }
  }

  /// Returns the contract as TypeScript writes it: `(name?: Type, ...) => Returns` for a callable, the type for a
  /// value.
  pub fn get_contract(&self) -> String {
    match self {
      Self::Callable(callable) => format!(
        "({}) => {}",
        callable
          .params
          .iter()
          .map(|parameter| parameter.get_contract())
          .collect::<Vec<String>>()
          .join(", "),
        callable.returns,
      ),
      Self::Value(value) => value.type_name.clone(),
    }
  }
}
