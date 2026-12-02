/// Setting override over the preset: dotted path from the root, such as `view.shadows.resolution`, written value, and
/// origin for logs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct GameSettingOverride {
  pub path: String,
  pub value: String,
  pub origin: String,
}

impl GameSettingOverride {
  /// Parses an argument `<path>=<value>`; `None` without `=` or a path.
  pub(crate) fn parse_argument(argument: &str) -> Option<Self> {
    let (path, value) = argument.split_once('=')?;
    let path: &str = path.trim();

    (!path.is_empty()).then(|| Self {
      path: path.to_owned(),
      value: value.trim().to_owned(),
      origin: String::from("--set"),
    })
  }
}
