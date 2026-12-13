use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::json;

use crate::{SettingField, SettingKind, SettingNode, SettingNumber, SettingSchema};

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
struct Look {
  is_bloomed: bool,
  #[setting(min = 0, max = 3)]
  scale: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
struct Settings {
  is_on: bool,
  quality: Quality,
  #[setting(none = "the first that starts")]
  preferred: Option<Quality>,
  #[setting(min = 0, max = 1)]
  share: f32,
  #[setting(min = 0, max = 360, none = "no limit")]
  limit: Option<u32>,
  #[setting(list, min = 0.5, max = 2, least = 1, most = 2)]
  widths: Vec<f32>,
  #[setting(list, min = 0, max = 1)]
  tint: [f32; 3],
  #[setting(tuning)]
  look: Look,
  /// Set some other way than by the settings.
  #[setting(skip)]
  seed: u64,
}

fn number(min: f32, max: f32, is_integer: bool) -> SettingKind {
  SettingKind::Number(SettingNumber {
    min,
    max,
    is_integer,
    recommended: None,
    wasted_above: None,
  })
}

fn field(kind: SettingKind) -> SettingNode {
  SettingNode::Field(SettingField::from(kind))
}

fn optional(kind: SettingKind, none: &str) -> SettingNode {
  SettingNode::Field(SettingField {
    none: Some(String::from(none)),
    ..SettingField::from(kind)
  })
}

fn tuning(kind: SettingKind) -> SettingNode {
  SettingNode::Field(SettingField {
    is_tuning: true,
    ..SettingField::from(kind)
  })
}

#[test]
fn describes_each_field_under_its_serialized_name_leaving_one_skipped() {
  let quality = || SettingKind::Choice {
    values: vec![String::from("low"), String::from("ultra")],
  };
  let expected: BTreeMap<String, SettingNode> = BTreeMap::from([
    (String::from("isOn"), field(SettingKind::Flag)),
    (String::from("quality"), field(quality())),
    (String::from("preferred"), optional(quality(), "the first that starts")),
    (String::from("share"), field(number(0.0, 1.0, false))),
    (String::from("limit"), optional(number(0.0, 360.0, true), "no limit")),
    (
      String::from("widths"),
      field(SettingKind::List {
        min: 0.5,
        max: 2.0,
        least: 1,
        most: 2,
      }),
    ),
    (
      String::from("tint"),
      field(SettingKind::List {
        min: 0.0,
        max: 1.0,
        least: 3,
        most: 3,
      }),
    ),
    (
      String::from("look"),
      SettingNode::Group(BTreeMap::from([
        (String::from("isBloomed"), tuning(SettingKind::Flag)),
        (String::from("scale"), tuning(number(0.0, 3.0, false))),
      ])),
    ),
  ]);

  assert_eq!(Settings::describe(), SettingNode::Group(expected));
}

#[test]
fn writes_a_field_s_kind_beside_its_bounds_none_and_audience() {
  let described: SettingNode = Settings::describe();

  assert_eq!(
    serde_json::to_value(described.find_field(["limit"])).unwrap(),
    json!({
      "kind": "number",
      "min": 0.0,
      "max": 360.0,
      "isInteger": true,
      "recommended": null,
      "wastedAbove": null,
      "none": "no limit",
      "isTuning": false,
    }),
    "the kind flattened, as an editor reads a field by its `kind`"
  );
  assert_eq!(
    serde_json::to_value(described.find_field(["look", "isBloomed"])).unwrap(),
    json!({ "kind": "flag", "none": null, "isTuning": true })
  );
}

#[test]
fn holds_numbers_lists_arrays_and_set_optional_numbers_to_their_bounds() {
  let mut settings: Settings = Settings {
    is_on: true,
    quality: Quality::High,
    preferred: Some(Quality::High),
    share: f32::NAN,
    limit: Some(1000),
    widths: vec![0.1, 3.0, 1.0],
    tint: [-1.0, 0.5, f32::NAN],
    look: Look {
      is_bloomed: true,
      scale: 9.0,
    },
    seed: 7,
  };

  settings.hold_to_bounds();

  assert_eq!(settings.share, 0.0, "not a number is the least");
  assert_eq!(settings.limit, Some(360));
  assert_eq!(settings.widths, [0.5, 2.0]);
  assert_eq!(
    settings.tint,
    [0.0, 0.5, 0.0],
    "an array's numbers held, its length its own"
  );
  assert_eq!(settings.look.scale, 3.0, "a tunable is held like any setting");
  assert_eq!(settings.seed, 7);

  settings.limit = None;
  settings.preferred = None;
  settings.hold_to_bounds();

  assert_eq!(settings.limit, None, "none stays none");
  assert_eq!(settings.preferred, None);
}
