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
  /// Overrides of the rules that name a sound exactly, by its path.
  files: HashMap<String, Vec<SoundSettingsOverride>>,
  /// Overrides of the rules with a mask, the closest mask first.
  masks: Vec<MaskOverride>,
  /// Overrides of the rules for a directory, by its path.
  directories: HashMap<String, Vec<SoundSettingsOverride>>,
}

/// Override for the sounds that a mask fits.
#[derive(Clone, Debug)]
struct MaskOverride {
  mask: SoundMask,
  settings: SoundSettingsOverride,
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
    let mut table: Self = Self {
      presets,
      ..Self::default()
    };

    rules.sort_by(|left, right| left.name.cmp(&right.name));

    for SoundRule { name, scope, settings } in rules {
      if let Some(preset) = &settings.preset
        && !table.presets.contains_key(preset)
      {
        return Err(XrfError::invalid(format!(
          "the sound rule '{name}' names the preset '{preset}', which does not exist"
        )));
      }

      match scope {
        SoundRuleScope::Directory(directory) => {
          table
            .directories
            .entry(String::from(directory.as_str()))
            .or_default()
            .push(settings);
        }
        SoundRuleScope::Files(masks) => {
          for mask in masks {
            let settings: SoundSettingsOverride = settings.clone();

            if mask.is_exact() {
              table
                .files
                .entry(String::from(mask.as_str()))
                .or_default()
                .push(settings);
            } else {
              table.masks.push(MaskOverride { mask, settings });
            }
          }
        }
      }
    }

    // A stable sort, so masks of one length stay in the order of their rules.
    table.masks.sort_by_key(|it| Reverse(it.mask.count_literals()));

    Ok(table)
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
    let masks = self
      .masks
      .iter()
      .filter(|it| it.mask.matches(&sound))
      .map(|it| &it.settings);
    let directories = sound
      .rmatch_indices('\\')
      .filter_map(|(end, _)| self.directories.get(&sound[..end]))
      .flatten();
    let mut resolved: SoundSettingsOverride = SoundSettingsOverride::default();

    for settings in beside
      .into_iter()
      .chain(self.files.get(&sound).into_iter().flatten())
      .chain(masks)
      .chain(directories)
    {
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
}
