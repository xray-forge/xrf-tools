/// A setting a panel's rows set: its dotted path and its value, as the console line writes both.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DevtoolsSettingChange {
  pub path: String,
  pub value: String,
}
