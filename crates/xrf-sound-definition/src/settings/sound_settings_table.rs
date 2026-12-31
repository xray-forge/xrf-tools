use std::cmp::Reverse;

use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

use crate::rule::sound_mask::SoundMask;
use crate::rule::sound_rule::SoundRule;
use crate::rule::sound_rule_scope::SoundRuleScope;
use crate::settings::sound_rule_closeness::SoundRuleCloseness;
use crate::settings::sound_rule_fit::SoundRuleFit;
use crate::settings::sound_rule_tie::SoundRuleTie;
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

  pub fn count_rules(&self) -> usize {
    self.rules.len()
  }

  /// Returns every rule by name.
  pub fn get_rules(&self) -> &[SoundRule] {
    &self.rules
  }

  /// Returns the settings of `sound`, its path under `sounds` without the extension.
  ///
  /// Each setting comes from the first that sets it: a rule with the exact path, a mask, the nearest directory, those
  /// around it, then the defaults. A rule that names a preset sets everything, so the search ends there.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path.
  pub fn resolve(&self, sound: &str) -> XrfResult<SoundSettings> {
    let sound: String = XrayLogicalPath::normalize(sound)?;
    let mut resolved: SoundSettingsOverride = SoundSettingsOverride::default();

    for SoundRuleFit { rule, .. } in self.find_rules(&sound) {
      resolved.fill_from(&rule.settings);

      if let Some(preset) = self.find_preset(rule) {
        return Ok(resolved.apply_to(preset));
      }
    }

    Ok(resolved.apply_to(&SoundSettings::default()))
  }

  /// Returns the rules that fit `sound`, each once, the closest first. The first that sets a setting or names a
  /// preset is the one that [`Self::resolve`] takes the setting from.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path.
  pub fn list_rules(&self, sound: &str) -> XrfResult<Vec<&SoundRule>> {
    Ok(self.list_fits(sound)?.into_iter().map(|it| it.rule).collect())
  }

  /// Returns the ties of rules that fit `sound` equally well and set a setting to different values, which no closer
  /// rule sets.
  ///
  /// # Errors
  ///
  /// Returns an error when `sound` is no path.
  pub fn list_ties(&self, sound: &str) -> XrfResult<Vec<SoundRuleTie<'_>>> {
    let fits: Vec<SoundRuleFit<'_>> = self.list_fits(sound)?;
    let mut ties: Vec<SoundRuleTie<'_>> = Vec::new();
    let mut closer: SoundSettingsOverride = SoundSettingsOverride::default();

    for (index, winner) in fits.iter().enumerate() {
      let decided: SoundSettingsOverride = self.expand(winner.rule);
      let rivals = fits[index + 1..]
        .iter()
        .take_while(|it| it.closeness == winner.closeness);

      for loser in rivals {
        let other: SoundSettingsOverride = self.expand(loser.rule);

        if closer.fill_from_all([&decided, &other]) != closer.fill_from_all([&other, &decided]) {
          ties.push(SoundRuleTie {
            winner: &winner.rule.name,
            loser: &loser.rule.name,
          });
        }
      }

      closer.fill_from(&decided);
    }

    Ok(ties)
  }

  /// Returns the fits of the rules to `sound`, the closest first and the closest alone of each rule.
  fn list_fits(&self, sound: &str) -> XrfResult<Vec<SoundRuleFit<'_>>> {
    let mut fits: Vec<SoundRuleFit<'_>> = Vec::new();

    // Several names of one rule may fit.
    for fit in self.find_rules(&XrayLogicalPath::normalize(sound)?) {
      if !fits.iter().any(|it| std::ptr::eq(it.rule, fit.rule)) {
        fits.push(fit);
      }
    }

    Ok(fits)
  }

  /// Finds the rules that fit `sound`, a normalized path, the closest first.
  fn find_rules<'a>(&'a self, sound: &str) -> impl Iterator<Item = SoundRuleFit<'a>> {
    let files = self
      .files
      .get(sound)
      .into_iter()
      .flatten()
      .map(|rule| self.create_fit(*rule, SoundRuleCloseness::File));
    let masks = self
      .masks
      .iter()
      .filter(|(mask, _)| mask.matches(sound))
      .map(|(mask, rule)| self.create_fit(*rule, SoundRuleCloseness::Mask(mask.count_literals())));
    let directories = sound
      .rmatch_indices('\\')
      .filter_map(|(end, _)| Some((end, self.directories.get(&sound[..end])?)))
      .flat_map(move |(end, rules)| {
        rules
          .iter()
          .map(move |rule| self.create_fit(*rule, SoundRuleCloseness::Directory(end)))
      });

    files.chain(masks).chain(directories)
  }

  fn create_fit(&self, rule: usize, closeness: SoundRuleCloseness) -> SoundRuleFit<'_> {
    SoundRuleFit {
      rule: &self.rules[rule],
      closeness,
    }
  }

  /// Returns the preset of `rule`, `None` for a rule that names none, since [`Self::new`] refuses a missing one.
  fn find_preset(&self, rule: &SoundRule) -> Option<&SoundSettings> {
    self.presets.get(rule.settings.preset.as_ref()?)
  }

  /// Returns every setting that `rule` sets, those of its preset among them.
  fn expand(&self, rule: &SoundRule) -> SoundSettingsOverride {
    self.find_preset(rule).map_or_else(
      || rule.settings.clone(),
      |preset| SoundSettingsOverride::from(&rule.settings.apply_to(preset)),
    )
  }
}
