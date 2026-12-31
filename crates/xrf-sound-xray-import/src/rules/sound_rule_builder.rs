use xrf_collections::{BTreeMap, HashMap, HashSet};
use xrf_definition::DefinitionKey;
use xrf_error::XrfResult;
use xrf_sound_definition::{
  SoundDirectory, SoundMask, SoundRule, SoundRuleScope, SoundSettings, SoundSettingsOverride,
};

use crate::rules::directory_rule_planner::DirectoryRulePlanner;
use crate::rules::name_masks::NameMasks;
use crate::rules::planned_rule::PlannedRule;
use crate::rules::planned_sound::PlannedSound;
use crate::rules::sound_rule_group::SoundRuleGroup;

/// Builder of the rules that give sounds their settings.
///
/// Each rule sets only what its sounds would not have without it, or names a preset that the rules beside it share.
#[derive(Debug, Default)]
pub(crate) struct SoundRuleBuilder {
  /// The different settings of the sounds. Plans refer to them by index.
  settings: Vec<SoundSettings>,
  /// Names that the rules have.
  names: HashSet<String>,
}

impl SoundRuleBuilder {
  /// Number of rules in a group that share their settings from which these become a preset.
  const PRESET_RULES: usize = 5;

  /// Builds the rules of `sounds`, by the directory right under `sounds` that they are for, empty for the sounds in
  /// none.
  ///
  /// # Errors
  ///
  /// Returns an error when a rule cannot name a sound or its directory.
  pub(crate) fn build(sounds: &BTreeMap<String, SoundSettings>) -> XrfResult<BTreeMap<String, SoundRuleGroup>> {
    let mut builder: Self = Self::default();
    let defaults: usize = builder.index_settings(&SoundSettings::default());
    let sounds: Vec<PlannedSound<'_>> = sounds
      .iter()
      .map(|(sound, settings)| PlannedSound {
        parts: sound.split('\\').collect(),
        settings: builder.index_settings(settings),
      })
      .collect();

    DirectoryRulePlanner::plan(&sounds.iter().collect::<Vec<&PlannedSound<'_>>>(), defaults)
      .into_iter()
      .map(|(directory, rules)| Ok((String::from(directory), builder.build_group(rules)?)))
      .collect()
  }

  /// Returns the index of `settings`, which are added when no sound has had them yet.
  fn index_settings(&mut self, settings: &SoundSettings) -> usize {
    self.settings.iter().position(|it| it == settings).unwrap_or_else(|| {
      self.settings.push(*settings);
      self.settings.len() - 1
    })
  }

  /// Names the planned `rules`, and gives those that share their settings a preset, by the name of the first.
  fn build_group(&mut self, rules: Vec<PlannedRule>) -> XrfResult<SoundRuleGroup> {
    let mut group: SoundRuleGroup = SoundRuleGroup::default();
    let mut counts: HashMap<usize, usize> = HashMap::default();
    let mut presets: HashMap<usize, String> = HashMap::default();

    for rule in &rules {
      *counts.entry(rule.settings).or_default() += 1;
    }

    for rule in rules {
      let name: String = self.name_rule(&rule.paths[0]);
      let own: SoundSettings = self.settings[rule.settings];
      let settings: SoundSettingsOverride = if counts[&rule.settings] < Self::PRESET_RULES {
        Self::diff(&own, &self.settings[rule.inherited])
      } else {
        let preset: &String = presets.entry(rule.settings).or_insert_with(|| {
          group.presets.insert(name.clone(), own);
          name.clone()
        });

        SoundSettingsOverride {
          preset: Some(preset.clone()),
          ..SoundSettingsOverride::default()
        }
      };

      group.rules.push(SoundRule {
        name,
        scope: Self::create_scope(&rule)?,
        settings,
      });
    }

    Ok(group)
  }

  fn create_scope(rule: &PlannedRule) -> XrfResult<SoundRuleScope> {
    if rule.is_directory {
      SoundDirectory::new(&rule.paths[0]).map(SoundRuleScope::Directory)
    } else {
      rule
        .paths
        .iter()
        .map(|it| SoundMask::new(it))
        .collect::<XrfResult<Vec<SoundMask>>>()
        .map(SoundRuleScope::Files)
    }
  }

  /// Returns a name that no rule has yet: the words of `path` with dots between its directories, and a number when it
  /// is taken.
  fn name_rule(&mut self, path: &str) -> String {
    let base: String = path
      .split('\\')
      .map(NameMasks::strip)
      .filter(|it| !it.is_empty())
      .map(DefinitionKey::clean_name)
      .collect::<Vec<String>>()
      .join(".");
    let mut name: String = base.clone();
    let mut number: usize = 1;

    while !self.names.insert(name.clone()) {
      number += 1;
      name = format!("{base}_{number}");
    }

    name
  }

  /// Returns the settings of `settings` that `inherited` does not have.
  fn diff(settings: &SoundSettings, inherited: &SoundSettings) -> SoundSettingsOverride {
    let SoundSettings {
      min_distance,
      max_distance,
      volume,
      noise_distance,
      is_occluded,
    } = *settings;

    SoundSettingsOverride {
      preset: None,
      min_distance: (min_distance != inherited.min_distance).then_some(min_distance),
      max_distance: (max_distance != inherited.max_distance).then_some(max_distance),
      volume: (volume != inherited.volume).then_some(volume),
      noise_distance: (noise_distance != inherited.noise_distance).then_some(noise_distance),
      is_occluded: (is_occluded != inherited.is_occluded).then_some(is_occluded),
    }
  }
}
