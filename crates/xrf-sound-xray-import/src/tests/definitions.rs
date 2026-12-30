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

fn create(sounds: &[(&str, SoundSettings)]) -> XrfResult<ImportedSoundDefinitions> {
  ImportedSoundDefinitions::create(&sounds.iter().map(|(sound, it)| (String::from(*sound), *it)).collect())
}

#[test]
fn a_directory_has_what_most_of_its_sounds_have_and_the_others_are_named() -> XrfResult {
  let quiet: SoundSettings = SoundSettings {
    volume: 0.5,
    ..up_to(50.0)
  };
  let definitions: ImportedSoundDefinitions = create(&[
    ("$no_sound", up_to(10.0)),
    ("music\\outro", SoundSettings::default()),
    ("weapons\\ak74\\11", quiet),
    ("weapons\\ak74\\reload", quiet),
    ("weapons\\ak74\\shot_1", up_to(50.0)),
    ("weapons\\ak74\\shot_2", up_to(50.0)),
    ("weapons\\ak74\\shot_3", up_to(50.0)),
    ("weapons\\empty", SoundSettings::default()),
    (
      "weapons\\pm\\far\\shot",
      SoundSettings {
        is_occluded: false,
        ..up_to(20.0)
      },
    ),
    ("weapons\\pm\\shot_1", up_to(20.0)),
    ("weapons\\pm\\shot_2", up_to(20.0)),
  ])?;

  assert_eq!(definitions.rules, 6);
  assert_eq!(
    definitions.files,
    BTreeMap::from([
      (
        String::from("definitions\\sounds\\sounds.ltx"),
        String::from("[sound_rule._no_sound]\nfiles = $no_sound\nmax_distance = 10\n")
      ),
      (
        String::from("definitions\\sounds\\weapons.ltx"),
        [
          "[sound_rule.weapons]\ndirectory = weapons\nmax_distance = 50\n",
          "[sound_rule.weapons.empty]\nfiles = weapons\\empty\nmax_distance = 300\n",
          "[sound_rule.weapons.ak74.11]\nfiles = weapons\\ak74\\11, weapons\\ak74\\reload\nvolume = 0.5\n",
          "[sound_rule.weapons.pm]\ndirectory = weapons\\pm\nmax_distance = 20\n",
          "[sound_rule.weapons.pm.far]\ndirectory = weapons\\pm\\far\nis_occluded = false\n",
        ]
        .join("\n")
      ),
    ])
  );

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
    .flat_map(|it| it.lines())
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
  let definitions: ImportedSoundDefinitions = create(&[("shot", up_to(20.0)), ("sounds\\shot", up_to(30.0))])?;

  assert_eq!(
    definitions.files.keys().collect::<Vec<&String>>(),
    ["definitions\\sounds\\sounds.ltx"]
  );
  assert_eq!(definitions.rules, 2);

  Ok(())
}

#[test]
fn sounds_with_the_defaults_need_no_file() -> XrfResult {
  assert!(create(&[("music\\outro", SoundSettings::default())])?.files.is_empty());

  Ok(())
}
