/// Word that a choice setting accepts, and its label in a panel: `pbrNeutral` shows as the console's `pbr_neutral`, and
/// an adapter's `10de:2684` as its name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevtoolsSettingChoice {
  pub word: String,
  /// Label, unique among the setting's choices, since a pick is found by it.
  pub label: String,
}
