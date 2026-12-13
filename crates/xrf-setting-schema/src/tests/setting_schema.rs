use std::collections::BTreeMap;

use serde::Serialize;

use crate::{SettingField, SettingNode, SettingNumber, SettingSchema};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
enum Quality {
  #[expect(dead_code, reason = "described as a choice, never built")]
  Low,
  #[serde(rename = "ultra")]
  High,
}

#[derive(Clone, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
struct Settings {
  is_on: bool,
  quality: Quality,
  #[setting(min = 0, max = 1)]
  share: f32,
  #[setting(min = 0, max = 360)]
  limit: Option<u32>,
  #[setting(list, min = 0.5, max = 2, most = 2)]
  widths: Vec<f32>,
  /// Set some other way than by the settings.
  #[setting(skip)]
  seed: u64,
}

fn number(min: f32, max: f32, is_integer: bool, is_optional: bool) -> SettingField {
  SettingField::Number(SettingNumber {
    min,
    max,
    is_integer,
    is_optional,
    recommended: None,
    wasted_above: None,
  })
}

#[test]
fn describes_each_field_under_its_serialized_name_leaving_one_skipped() {
  let expected: BTreeMap<String, SettingNode> = BTreeMap::from([
    (String::from("isOn"), SettingNode::Field(SettingField::Flag)),
    (
      String::from("quality"),
      SettingNode::Field(SettingField::Choice {
        values: vec![String::from("low"), String::from("ultra")],
      }),
    ),
    (
      String::from("share"),
      SettingNode::Field(number(0.0, 1.0, false, false)),
    ),
    (
      String::from("limit"),
      SettingNode::Field(number(0.0, 360.0, true, true)),
    ),
    (
      String::from("widths"),
      SettingNode::Field(SettingField::List {
        min: 0.5,
        max: 2.0,
        most: 2,
      }),
    ),
  ]);

  assert_eq!(Settings::describe(), SettingNode::Group(expected));
  assert_eq!(
    Settings::describe().find_field(["limit"]),
    Some(&number(0.0, 360.0, true, true))
  );
}

#[test]
fn holds_numbers_lists_and_set_optional_numbers_to_their_bounds() {
  let mut settings: Settings = Settings {
    is_on: true,
    quality: Quality::High,
    share: f32::NAN,
    limit: Some(1000),
    widths: vec![0.1, 3.0, 1.0],
    seed: 7,
  };

  settings.hold_to_bounds();

  assert_eq!(settings.share, 0.0, "not a number is the least");
  assert_eq!(settings.limit, Some(360));
  assert_eq!(settings.widths, [0.5, 2.0]);
  assert_eq!(settings.seed, 7);

  settings.limit = None;
  settings.hold_to_bounds();

  assert_eq!(settings.limit, None, "none stays none");
}
