use crate::rule::sound_rule::SoundRule;
use crate::settings::sound_rule_closeness::SoundRuleCloseness;

/// Rule that fits a sound.
pub(crate) struct SoundRuleFit<'a> {
  pub(crate) rule: &'a SoundRule,
  pub(crate) closeness: SoundRuleCloseness,
}
