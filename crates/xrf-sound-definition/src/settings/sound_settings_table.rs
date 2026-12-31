use std::cmp::Reverse;

use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

use crate::rule::sound_mask::SoundMask;
use crate::rule::sound_rule::SoundRule;
use crate::rule::sound_rule_scope::SoundRuleScope;
use crate::settings::sound_settings::SoundSettings;
use crate::settings::sound_settings_override::SoundSettingsOverride;

/// Settings of every sound of a game, found by the sound's path.
#[derive(Clone, Debug, Default)]
pub struct SoundSettingsTable {
  presets: BTreeMap<String, SoundSettings>,
  /// Every rule by name, which the other fields refer to by its place here.
  rules: Vec<SoundRule>,
  /// Rules that name a sound exactly, by its path.
  files: HashMap<String, Vec<usize>>,
  /// Rules with a mask, the closest mask first.
  masks: Vec<(SoundMask, usize)>,
  /// Rules for a directory, by its path.
  directories: HashMap<String, Vec<usize>>,
}

impl SoundSettingsTable {
  /// Creates the table of `rules`, which take their presets from `presets` by name.
  ///
  /// Of rules that fit a sound equally well, the first by name wins.
  ///
  /// # Errors
  ///
  /// Returns an error when a rule names a preset that is not in `presets`.
  pub fn new(presets: BTreeMap<String, SoundSettings>, mut rules: Vec<SoundRule>) -> XrfResult<Self> {
    let mut files: HashMap<String, Vec<usize>> = HashMap::default();
    let mut masks: Vec<(SoundMask, usize)> = Vec::new();
    let mut directories: HashMap<String, Vec<usize>> = HashMap::default();

    rules.sort_by(|left, right| left.name.cmp(&right.name));

    for (index, SoundRule { name, scope, settings }) in rules.iter().enumerate() {
      if let Some(preset) = &settings.preset
        && !presets.contains_key(preset)
      {
        return Err(XrfError::invalid(format!(
          "the sound rule '{name}' names the preset '{preset}', which does not exist"
        )));
      }

      match scope {
        SoundRuleScope::Directory(directory) => {
          directories
            .entry(String::from(directory.as_str()))
            .or_default()
            .push(index);
        }
        SoundRuleScope::Files(names) => {
          for mask in names {
            if mask.is_exact() {
              files.entry(String::from(mask.as_str())).or_default().push(index);
            } else {
              masks.push((mask.clone(), index));
            }
          }
        }
      }
    }

    // A stable sort, so masks of one length stay in the order of their rules.
    masks.sort_by_key(|(mask, _)| Reverse(mask.count_literals()));

    Ok(Self {
      presets,
      rules,
      files,
      masks,
      directories,
    })
  }

  pub fn count_presets(&self) -> usize {
    self.presets.len()
  }

  pub fn has_preset(&self, name: &str) -> bool {
    self.presets.contains_key(name)
  }

  pub fn count_rules(&self) -> usize {
    self.rules.len()
  }

  /// Returns the settings of `sound`, its path under `sounds` without the extension. `beside` is what the file beside
  /// the sound sets.
  ///
  /// Each setting comes from the first that sets it: `beside`, a rule with the exact path, a mask, the nearest
  /// directory, those around it, then the defaults. Whatever names a preset sets everything, so the search ends there.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path, or `beside` names a preset that does not exist.
  pub fn resolve(&self, sound: &str, beside: Option<&SoundSettingsOverride>) -> XrfResult<SoundSettings> {
    let sound: String = XrayLogicalPath::normalize(sound)?;
    let rules = self.find_rules(&sound).map(|it| &it.settings);
    let mut resolved: SoundSettingsOverride = SoundSettingsOverride::default();

    for settings in beside.into_iter().chain(rules) {
      resolved.fill_from(settings);

      if let Some(name) = &settings.preset {
        let preset: &SoundSettings = self
          .presets
          .get(name)
          .ok_or_else(|| XrfError::invalid(format!("the sound preset '{name}' does not exist")))?;

        return Ok(resolved.apply_to(preset));
      }
    }

    Ok(resolved.apply_to(&SoundSettings::default()))
  }

  /// Returns the rules that fit `sound`, each once, the closest first. The first that sets a setting or names a preset is the one
  /// that [`Self::resolve`] takes the setting from.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path.
  pub fn list_rules(&self, sound: &str) -> XrfResult<Vec<&SoundRule>> {
    let mut rules: Vec<&SoundRule> = Vec::new();

    // Several names of one rule may fit.
    for rule in self.find_rules(&XrayLogicalPath::normalize(sound)?) {
      if !rules.iter().any(|it| std::ptr::eq(*it, rule)) {
        rules.push(rule);
      }
    }

    Ok(rules)
  }

  /// Finds the rules that fit `sound`, a normalized path, the closest first.
  fn find_rules<'a>(&'a self, sound: &str) -> impl Iterator<Item = &'a SoundRule> {
    let masks = self
      .masks
      .iter()
      .filter(|(mask, _)| mask.matches(sound))
      .map(|(_, rule)| rule);
    let directories = sound
      .rmatch_indices('\\')
      .filter_map(|(end, _)| self.directories.get(&sound[..end]))
      .flatten();

    self
      .files
      .get(sound)
      .into_iter()
      .flatten()
      .chain(masks)
      .chain(directories)
      .map(|rule| &self.rules[*rule])
  }
}
