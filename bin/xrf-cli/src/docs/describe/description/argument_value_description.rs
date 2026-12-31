use clap::builder::PossibleValue;
use serde::Serialize;

/// Value an argument allows.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArgumentValueDescription {
  pub name: String,
  /// Effect of choosing the value, when its declaration says it.
  pub help: Option<String>,
}

impl From<&PossibleValue> for ArgumentValueDescription {
  fn from(value: &PossibleValue) -> Self {
    Self {
      name: value.get_name().to_owned(),
      help: value.get_help().map(ToString::to_string),
    }
  }
}
