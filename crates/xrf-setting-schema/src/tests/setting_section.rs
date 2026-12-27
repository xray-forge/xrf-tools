use serde::Serialize;

use crate::{SettingSchema, SettingSection};

#[derive(Clone, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
struct Light {
  /// Brightness.
  #[setting(min = 0, max = 8)]
  intensity: f32,
  /// Colour.
  #[setting(list, min = 0, max = 1)]
  color: [f32; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
struct Look {
  rim_light: Light,
  /// Whether it is sharp.
  is_sharp: bool,
  /// Samples.
  #[setting(min = 1, max = 64)]
  samples: u32,
  /// Angle.
  #[setting(min = 0, max = 90, integer)]
  angle: f32,
}

fn look() -> Look {
  Look {
    rim_light: Light {
      intensity: 2.0,
      color: [1.0, 0.5, 0.25],
    },
    is_sharp: true,
    samples: 16,
    angle: 45.0,
  }
}

#[test]
fn lists_every_setting_under_a_flat_key_and_sets_each_back() {
  let listed: Vec<(String, String)> = SettingSection::list(&look());
  let mut read: Look = Look {
    rim_light: Light {
      intensity: 0.0,
      color: [0.0; 3],
    },
    is_sharp: false,
    samples: 1,
    angle: 0.0,
  };

  assert_eq!(
    listed,
    [
      ("rim_light_intensity", "2"),
      ("rim_light_color", "1, 0.5, 0.25"),
      ("is_sharp", "true"),
      ("samples", "16"),
      ("angle", "45")
    ]
    .map(|(key, value)| (String::from(key), String::from(value)))
  );

  for (key, value) in &listed {
    assert_eq!(SettingSection::set(&mut read, key, value), Ok(true), "{key}");
  }

  assert_eq!(read, look());
}

#[test]
fn lists_only_what_changed() {
  let mut changed: Look = look();

  changed.rim_light.intensity = 3.5;

  assert_eq!(
    SettingSection::list_changes(&changed, &look()),
    [(String::from("rim_light_intensity"), String::from("3.5"))]
  );
}

#[test]
fn answers_for_a_key_it_lacks_and_refuses_a_value_past_its_bounds() {
  assert_eq!(SettingSection::set(&mut look(), "rim_light", "1"), Ok(false));
  assert_eq!(
    SettingSection::set(&mut look(), "rim_light_intensity", "9"),
    Err(String::from("rim_light_intensity is 0 to 8, not 9"))
  );
  assert_eq!(
    SettingSection::set(&mut look(), "rim_light_color", "1, 2, 0"),
    Err(String::from("rim_light_color holds numbers from 0 to 1, not 1, 2, 0"))
  );
  assert!(SettingSection::set(&mut look(), "is_sharp", "maybe").is_err());
}

#[test]
fn takes_a_whole_number_however_it_is_written_and_refuses_a_part_of_one() {
  let mut read: Look = look();

  for (key, value) in [
    ("samples", "32"),
    ("samples", "32.0"),
    ("angle", "30"),
    ("angle", "30.0"),
  ] {
    assert_eq!(SettingSection::set(&mut read, key, value), Ok(true), "{key} = {value}");
  }

  assert_eq!((read.samples, read.angle), (32, 30.0));
  assert_eq!(
    SettingSection::set(&mut read, "samples", "65"),
    Err(String::from("samples is a whole number, 1 to 64, not 65"))
  );
  assert_eq!(
    SettingSection::set(&mut read, "samples", "1.5"),
    Err(String::from("samples: '1.5' is no whole number"))
  );
  assert_eq!(
    SettingSection::set(&mut read, "angle", "1.5"),
    Err(String::from("angle is a whole number, 0 to 90, not 1.5"))
  );
}
