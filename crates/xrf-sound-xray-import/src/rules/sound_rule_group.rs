use xrf_collections::BTreeMap;
use xrf_sound_definition::{SoundRule, SoundSettings};

/// Rules of the sounds in one directory right under `sounds`, or of those in none, with the presets that they name.
#[derive(Clone, Debug, Default)]
pub(crate) struct SoundRuleGroup {
  pub(crate) presets: BTreeMap<String, SoundSettings>,
  pub(crate) rules: Vec<SoundRule>,
}
