/// A word a setting's choice takes and the label a panel shows it by: a variant stored as `pbrNeutral` shown as the
/// console writes it, `pbr_neutral`, or an adapter's `10de:2684` shown by its name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevtoolsSettingChoice {
  pub word: String,
  /// Of this choice alone among its setting's, as a pick is told by it.
  pub label: String,
}
