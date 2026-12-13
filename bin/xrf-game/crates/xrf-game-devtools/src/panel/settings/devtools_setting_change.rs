/// A setting a panel's rows set or unset: its dotted path, as the console line writes it, and its value as the console
/// writes it, or `None` to unset one its schema says may be unset.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DevtoolsSettingChange {
  pub path: String,
  pub value: Option<String>,
}
