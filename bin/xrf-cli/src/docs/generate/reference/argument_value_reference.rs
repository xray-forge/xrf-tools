use clap::builder::PossibleValue;

/// Value an argument allows.
pub(crate) struct ArgumentValueReference {
  pub name: String,
  /// What the value selects, when its declaration says it.
  pub help: Option<String>,
}

impl From<&PossibleValue> for ArgumentValueReference {
  fn from(value: &PossibleValue) -> Self {
    Self {
      name: value.get_name().to_owned(),
      help: value.get_help().map(ToString::to_string),
    }
  }
}
