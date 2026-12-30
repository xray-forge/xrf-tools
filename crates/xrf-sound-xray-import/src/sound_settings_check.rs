use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_sound_definition::{SoundRule, SoundSettings, SoundSettingsOverride, SoundSettingsTable};

/// Reader of one setting as text, `None` when it is not set.
type SettingReader = fn(&SoundSettingsOverride) -> Option<String>;

/// Check that a table gives sounds the settings they have to have.
pub(crate) struct SoundSettingsCheck;

impl SoundSettingsCheck {
  /// Looks up each of `sounds` in `table`.
  ///
  /// # Errors
  ///
  /// Returns an error with the first sound that gets other settings than its own, the rule that sets each, and the
  /// number of such sounds.
  pub(crate) fn check(sounds: &BTreeMap<String, SoundSettings>, table: &SoundSettingsTable) -> XrfResult {
    let mut first: Option<String> = None;
    let mut count: usize = 0;

    for (sound, own) in sounds {
      let found: SoundSettings = table.resolve(sound, None)?;

      if found != *own {
        count += 1;

        if first.is_none() {
          first = Some(Self::describe(sound, own, &found, &table.list_rules(sound)?));
        }
      }
    }

    match first {
      Some(first) => Err(XrfError::invalid(format!(
        "The rules change the settings of {count} sound(s): {first}"
      ))),
      None => Ok(()),
    }
  }

  /// Describes each setting of `sound` that is not its `own`, with the first of `rules` that sets it.
  fn describe(sound: &str, own: &SoundSettings, found: &SoundSettings, rules: &[&SoundRule]) -> String {
    let own: SoundSettingsOverride = SoundSettingsOverride::from(own);
    let found: SoundSettingsOverride = SoundSettingsOverride::from(found);
    let fields: [(&str, SettingReader); 5] = [
      ("min_distance", |it| it.min_distance.map(|it| it.to_string())),
      ("max_distance", |it| it.max_distance.map(|it| it.to_string())),
      ("volume", |it| it.volume.map(|it| it.to_string())),
      ("noise_distance", |it| it.noise_distance.map(|it| it.to_string())),
      ("is_occluded", |it| it.is_occluded.map(|it| it.to_string())),
    ];
    let differences: Vec<String> = fields
      .into_iter()
      .filter(|(_, read)| read(&own) != read(&found))
      .map(|(name, read)| {
        let source: String = rules
          .iter()
          .find(|it| it.settings.preset.is_some() || read(&it.settings).is_some())
          .map_or_else(|| String::from("the defaults"), |it| format!("the rule '{}'", it.name));

        format!(
          "{name} is {} by {source}, not {}",
          read(&found).unwrap_or_default(),
          read(&own).unwrap_or_default()
        )
      })
      .collect();

    format!("'{sound}': {}", differences.join(", "))
  }
}
