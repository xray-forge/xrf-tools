use crate::rule::sound_rule_scope::SoundRuleScope;
use crate::settings::sound_settings_override::SoundSettingsOverride;

/// Rule that gives settings to sounds by their paths.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundRule {
  pub name: String,
  pub scope: SoundRuleScope,
  pub settings: SoundSettingsOverride,
}

impl SoundRule {
  /// Kind in the header of the definition.
  pub const KIND: &'static str = "sound_rule";
}
