use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_sound_definition::{
  SoundDirectory, SoundRule, SoundRuleScope, SoundSettings, SoundSettingsOverride, SoundSettingsTable,
};

use crate::rules::sound_settings_check::SoundSettingsCheck;

#[test]
fn a_changed_setting_is_told_with_the_rule_that_sets_it() -> XrfResult {
  let rule: SoundRule = SoundRule {
    name: String::from("weapons"),
    scope: SoundRuleScope::Directory(SoundDirectory::new("weapons")?),
    settings: SoundSettingsOverride {
      max_distance: Some(50.0),
      ..SoundSettingsOverride::default()
    },
  };
  let table: SoundSettingsTable = SoundSettingsTable::new(BTreeMap::new(), vec![rule])?;
  let sounds: BTreeMap<String, SoundSettings> = BTreeMap::from([
    (String::from("music\\outro"), SoundSettings::default()),
    (
      String::from("weapons\\shot"),
      SoundSettings {
        volume: 0.5,
        max_distance: 20.0,
        ..SoundSettings::default()
      },
    ),
  ]);

  assert_eq!(
    SoundSettingsCheck::check(&sounds, &table).unwrap_err().to_string(),
    "Invalid error: The rules change the settings of 1 sound(s): 'weapons\\shot': max_distance is 50 by the rule \
     'weapons', not 20, volume is 1 by the defaults, not 0.5"
  );

  Ok(())
}
