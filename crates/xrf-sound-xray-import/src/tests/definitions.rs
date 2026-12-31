use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_sound_definition::SoundSettings;

use crate::ImportedSoundDefinitions;

fn up_to(max_distance: f32) -> SoundSettings {
  SoundSettings {
    max_distance,
    ..SoundSettings::default()
  }
}

/// Creates the files for `sounds`, with LF at the ends of their lines.
fn create(sounds: &[(&str, SoundSettings)]) -> XrfResult<ImportedSoundDefinitions> {
  let mut definitions: ImportedSoundDefinitions =
    ImportedSoundDefinitions::create(&sounds.iter().map(|(sound, it)| (String::from(*sound), *it)).collect())?;

  for file in definitions.files.values_mut() {
    file.text = file.text.replace("\r\n", "\n");
  }

  Ok(definitions)
}

/// Returns the text of the only file made for `sounds`.
fn write(sounds: &[(&str, SoundSettings)]) -> XrfResult<String> {
  let definitions: ImportedSoundDefinitions = create(sounds)?;

  assert_eq!(definitions.files.len(), 1);

  Ok(definitions.files.into_values().next().unwrap().text)
}

#[test]
fn a_directory_has_what_most_of_its_sounds_have_and_the_others_are_named() -> XrfResult {
  let quiet: SoundSettings = SoundSettings {
    volume: 0.5,
    ..up_to(50.0)
  };
  let text: String = write(&[
    ("music\\outro", SoundSettings::default()),
    ("weapons\\ak74\\11", quiet),
    ("weapons\\ak74\\reload", quiet),
    ("weapons\\ak74\\shot_1", up_to(50.0)),
    ("weapons\\ak74\\shot_2", up_to(50.0)),
    ("weapons\\ak74\\shot_3", up_to(50.0)),
    ("weapons\\empty", SoundSettings::default()),
  ])?;

  assert_eq!(
    text,
    [
      "[sound_rule.weapons]\ndirectory = weapons\nmax_distance = 50\n",
      "[sound_rule.weapons.empty]\nfiles = weapons\\empty\nmax_distance = 300\n",
      "[sound_rule.weapons.ak74.11]\nfiles = weapons\\ak74\\11, weapons\\ak74\\reload\nvolume = 0.5\n",
    ]
    .join("\n")
  );

  Ok(())
}

#[test]
fn alike_names_share_a_mask_that_fits_no_other() -> XrfResult {
  let text: String = write(&[
    ("a\\hit_1", up_to(20.0)),
    ("a\\hit_2", up_to(20.0)),
    ("a\\hit_far_1", up_to(20.0)),
    ("a\\step1", up_to(20.0)),
    ("a\\step2", up_to(20.0)),
    ("a\\stop", up_to(300.0)),
    ("a\\talk_1", up_to(300.0)),
    ("a\\talk_2", up_to(20.0)),
    ("a\\talk_3", up_to(20.0)),
    ("a\\wind", up_to(300.0)),
    ("a\\wind_1", up_to(300.0)),
    ("a\\wind_2", up_to(300.0)),
    ("a\\wind_3", up_to(300.0)),
    ("a\\wind_4", up_to(300.0)),
  ])?;

  assert_eq!(
    text,
    "[sound_rule.a.hit]\nfiles = a\\hit_*, a\\step*, a\\talk_2, a\\talk_3\nmax_distance = 20\n"
  );

  Ok(())
}

#[test]
fn directories_with_the_same_sounds_share_masks_and_an_exception_wins_over_them() -> XrfResult {
  let mut sounds: Vec<(String, SoundSettings)> = Vec::new();

  for voice in ["human_1", "human_2", "human_3"] {
    for number in 1..=4 {
      sounds.push((format!("voices\\{voice}\\talk\\joke_{number}"), up_to(40.0)));
      sounds.push((format!("voices\\{voice}\\idle\\breath_{number}"), up_to(40.0)));
      sounds.push((format!("voices\\{voice}\\fight\\attack_{number}"), up_to(150.0)));
    }
  }

  sounds.push((String::from("voices\\human_2\\fight\\whisper"), up_to(10.0)));

  let text: String = write(&sounds.iter().map(|(it, own)| (it.as_str(), *own)).collect::<Vec<_>>())?;

  assert_eq!(
    text,
    [
      "[sound_rule.voices]\ndirectory = voices\nmax_distance = 40\n",
      "[sound_rule.voices.fight]\nfiles = voices\\*\\fight\\*\nmax_distance = 150\n",
      "[sound_rule.voices.human_2.fight.whisper]\nfiles = voices\\human_2\\fight\\whisper\nmax_distance = 10\n",
    ]
    .join("\n")
  );

  Ok(())
}

#[test]
fn directories_too_deep_for_masks_have_rules_of_their_own() -> XrfResult {
  let text: String = write(&[
    ("a\\1\\b\\c\\d\\e\\shot", up_to(20.0)),
    ("a\\2\\b\\c\\d\\e\\shot", up_to(20.0)),
    ("a\\3\\b\\c\\d\\f\\shot", up_to(30.0)),
    ("a\\4\\b\\c\\d\\f\\shot", up_to(30.0)),
    ("a\\5\\b\\c\\d\\e\\shot", up_to(20.0)),
  ])?;

  assert_eq!(
    text,
    [
      "[sound_rule.a]\ndirectory = a\nmax_distance = 20\n",
      "[sound_rule.a.3]\ndirectory = a\\3\nmax_distance = 30\n",
      "[sound_rule.a.4]\ndirectory = a\\4\nmax_distance = 30\n",
    ]
    .join("\n")
  );

  Ok(())
}

#[test]
fn settings_of_many_rules_become_a_preset_named_as_the_first() -> XrfResult {
  let names: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];
  let mut sounds: Vec<(String, SoundSettings)> = Vec::new();

  // One sound of each gun is quiet, and another of each next one, so no mask fits two of them.
  for (index, gun) in names.iter().take(6).enumerate() {
    for name in names {
      let distance: f32 = if name == *gun { 5.0 } else { 100.0 + index as f32 };

      sounds.push((format!("weapons\\{gun}\\{name}"), up_to(distance)));
    }
  }

  let definitions: ImportedSoundDefinitions =
    create(&sounds.iter().map(|(it, own)| (it.as_str(), *own)).collect::<Vec<_>>())?;
  let file = &definitions.files["definitions\\sounds\\weapons.ltx"];

  assert_eq!(file.presets, 1, "{}", file.text);
  assert!(
    file.text.starts_with(
      "[sound_preset.weapons.a.a]\nmin_distance = 1\nmax_distance = 5\nvolume = 1\nnoise_distance = 300\n\
       is_occluded = true\n"
    ),
    "{}",
    file.text
  );
  assert_eq!(file.text.matches("preset = weapons.a.a\n").count(), 6);

  Ok(())
}

#[test]
fn rules_whose_names_come_out_equal_are_numbered() -> XrfResult {
  let definitions: ImportedSoundDefinitions = create(&[
    ("a b\\shot", up_to(20.0)),
    ("a_b\\shot", up_to(30.0)),
    ("a_b\\shot;1", up_to(40.0)),
    ("a_b\\shot_1", up_to(50.0)),
  ])?;
  let names: Vec<&str> = definitions
    .files
    .values()
    .flat_map(|it| it.text.lines())
    .filter(|it| it.starts_with('['))
    .collect();

  assert_eq!(
    names,
    [
      "[sound_rule.a_b]",
      "[sound_rule.a_b_2]",
      "[sound_rule.a_b.shot_1]",
      "[sound_rule.a_b.shot_1_2]"
    ]
  );

  Ok(())
}

#[test]
fn a_directory_named_as_the_file_of_the_root_shares_it() -> XrfResult {
  let definitions: ImportedSoundDefinitions = create(&[("$no_sound", up_to(20.0)), ("sounds\\shot", up_to(30.0))])?;

  assert_eq!(
    definitions
      .files
      .into_iter()
      .map(|(path, it)| (path, it.text))
      .collect::<BTreeMap<String, String>>(),
    BTreeMap::from([(
      String::from("definitions\\sounds\\sounds.ltx"),
      String::from(
        "[sound_rule._no_sound]\nfiles = $no_sound\nmax_distance = 20\n\n\
         [sound_rule.sounds]\ndirectory = sounds\nmax_distance = 30\n"
      )
    )])
  );

  Ok(())
}

#[test]
fn sounds_with_the_defaults_need_no_file() -> XrfResult {
  assert!(create(&[("music\\outro", SoundSettings::default())])?.files.is_empty());

  Ok(())
}
