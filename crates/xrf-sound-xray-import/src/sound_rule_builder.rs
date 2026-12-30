use xrf_collections::{BTreeMap, HashSet};
use xrf_definition::DefinitionKey;
use xrf_error::XrfResult;
use xrf_sound_definition::{
  SoundDirectory, SoundMask, SoundRule, SoundRuleScope, SoundSettings, SoundSettingsOverride,
};

/// Sound by its path, with its settings.
type Sound<'a> = (&'a str, &'a SoundSettings);

/// Builder of the rules that give sounds their settings.
///
/// A directory gets the settings that most of its sounds have, and each rule sets only what the directory around it does
/// not. The sounds that differ are named, those of one directory with the same settings by one rule.
#[derive(Debug, Default)]
pub(crate) struct SoundRuleBuilder {
  /// Rules by the directory right under `sounds` that they are for, empty for the sounds in none.
  rules: BTreeMap<String, Vec<SoundRule>>,
  /// Names that the rules have.
  names: HashSet<String>,
}

impl SoundRuleBuilder {
  /// Builds the rules of `sounds`, by the directory right under `sounds` that they are for.
  ///
  /// # Errors
  ///
  /// Returns an error when a rule cannot name a sound or its directory.
  pub(crate) fn build(sounds: &BTreeMap<String, SoundSettings>) -> XrfResult<BTreeMap<String, Vec<SoundRule>>> {
    let mut builder: Self = Self::default();
    let sounds: Vec<Sound<'_>> = sounds.iter().map(|(sound, it)| (sound.as_str(), it)).collect();

    // No rule is for all of `sounds`, so what fits no directory has the defaults.
    builder.push_below("", &sounds, &SoundSettings::default())?;

    Ok(builder.rules)
  }

  /// Adds the rules of `directory`, whose `sounds` are sorted and have the settings `inherited` without them.
  fn push_directory(&mut self, directory: &str, sounds: &[Sound<'_>], inherited: &SoundSettings) -> XrfResult {
    let settings: SoundSettings = Self::find_commonest(sounds, inherited);

    if settings != *inherited {
      self.push(
        directory,
        directory,
        SoundRuleScope::Directory(SoundDirectory::new(directory)?),
        Self::diff(&settings, inherited),
      );
    }

    self.push_below(directory, sounds, &settings)
  }

  /// Adds the rules of the `sounds` in `directory` that do not have its `settings`, and those of the directories in it.
  fn push_below(&mut self, directory: &str, sounds: &[Sound<'_>], settings: &SoundSettings) -> XrfResult {
    let start: usize = if directory.is_empty() { 0 } else { directory.len() + 1 };
    let (nested, direct): (Vec<Sound<'_>>, Vec<Sound<'_>>) = sounds
      .iter()
      .partition(|(sound, _)| Self::get_below(sound, start).is_some());
    let mut different: Vec<(&SoundSettings, Vec<SoundMask>)> = Vec::new();

    for (sound, own) in direct.into_iter().filter(|(_, own)| *own != settings) {
      let mask: SoundMask = SoundMask::new(sound)?;

      match different.iter_mut().find(|(it, _)| *it == own) {
        Some((_, masks)) => masks.push(mask),
        None => different.push((own, vec![mask])),
      }
    }

    for (own, masks) in different {
      let first: String = String::from(masks[0].as_str());

      self.push(
        directory,
        &first,
        SoundRuleScope::Files(masks),
        Self::diff(own, settings),
      );
    }

    // Sorted, so the sounds of one directory follow each other.
    for sounds in nested.chunk_by(|(left, _), (right, _)| Self::get_below(left, start) == Self::get_below(right, start))
    {
      if let Some(below) = Self::get_below(sounds[0].0, start) {
        self.push_directory(below, sounds, settings)?;
      }
    }

    Ok(())
  }

  /// Returns the directory of `sound` that ends first after the `start` of its path, `None` when there is none.
  fn get_below(sound: &str, start: usize) -> Option<&str> {
    sound[start..].find('\\').map(|it| &sound[..start + it])
  }

  /// Adds a rule in `directory` that has its name from `path`.
  fn push(&mut self, directory: &str, path: &str, scope: SoundRuleScope, settings: SoundSettingsOverride) {
    let top: &str = directory.split('\\').next().unwrap_or(directory);
    let name: String = self.name_rule(path);

    self
      .rules
      .entry(String::from(top))
      .or_default()
      .push(SoundRule { name, scope, settings });
  }

  /// Returns a name that no rule has yet: `path` with dots between its directories, and a number when it is taken.
  fn name_rule(&mut self, path: &str) -> String {
    let base: String = path
      .split('\\')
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

  /// Finds the settings that most of `sounds` have: `inherited` when no others are more common, else the first of
  /// those equally common.
  fn find_commonest(sounds: &[Sound<'_>], inherited: &SoundSettings) -> SoundSettings {
    let mut counts: Vec<(&SoundSettings, usize)> = vec![(inherited, 0)];

    for (_, settings) in sounds {
      match counts.iter_mut().find(|(it, _)| it == settings) {
        Some((_, count)) => *count += 1,
        None => counts.push((settings, 1)),
      }
    }

    let mut commonest: (&SoundSettings, usize) = counts[0];

    for candidate in counts {
      if candidate.1 > commonest.1 {
        commonest = candidate;
      }
    }

    *commonest.0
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
