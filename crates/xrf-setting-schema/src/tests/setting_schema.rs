use serde::Serialize;
use serde_json::json;
use xrf_collections::BTreeMap;

use crate::{
  SettingChoice, SettingEntry, SettingField, SettingKind, SettingNode, SettingNumber, SettingRefusal, SettingSchema,
  SettingValue,
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
enum Quality {
  /// Blurred picture.
  Low,
  /// Sharp picture,
  /// at a cost.
  #[serde(rename = "ultra")]
  High,
}

#[derive(Clone, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
struct Look {
  /// Whether it glows.
  is_bloomed: bool,
  /// Size of the glow; 1 is the designed size.
  #[setting(min = 0, max = 3)]
  scale: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
struct Settings {
  /// Whether it is on.
  is_on: bool,
  /// Quality of the picture,
  /// lowest first.
  ///
  /// It applies at the next start.
  quality: Quality,
  /// Quality tried first.
  #[setting(none = "the first that starts")]
  preferred: Option<Quality>,
  /// Share of it.
  #[setting(min = 0, max = 1)]
  share: f32,
  /// Most of it.
  #[setting(min = 0, max = 360, none = "no limit")]
  limit: Option<u32>,
  /// Widths of it.
  #[setting(list, min = 0.5, max = 2, least = 1, most = 2)]
  widths: Vec<f32>,
  /// Tint of it.
  #[setting(list, min = 0, max = 1)]
  tint: [f32; 3],
  /// Key of it.
  #[setting(supplied = "keys", none = "the default")]
  key: Option<String>,
  #[setting(tuning)]
  look: Look,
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

fn explained(node: SettingNode, about: &str) -> SettingNode {
  match node {
    SettingNode::Field(field) => SettingNode::Field(SettingField {
      about: String::from(about),
      ..field
    }),
    SettingNode::Group(group) => panic!("a field, not {group:?}"),
  }
}

fn create_settings() -> Settings {
  Settings {
    is_on: true,
    quality: Quality::High,
    preferred: None,
    share: 0.5,
    limit: Some(60),
    widths: vec![1.0, 1.5],
    tint: [0.25, 0.5, 1.0],
    key: Some(String::from("W")),
    look: Look {
      is_bloomed: false,
      scale: 2.0,
    },
    seed: 7,
  }
}

fn choice(value: &str) -> SettingValue {
  SettingValue::Choice(String::from(value))
}

#[test]
fn describes_each_field_under_its_serialized_name_leaving_one_skipped() {
  let quality = || SettingKind::Choice {
    values: vec![
      SettingChoice {
        value: String::from("low"),
        about: String::from("Blurred picture."),
      },
      SettingChoice {
        value: String::from("ultra"),
        about: String::from("Sharp picture, at a cost."),
      },
    ],
  };
  let expected: BTreeMap<String, SettingNode> = BTreeMap::from([
    (
      String::from("isOn"),
      explained(field(SettingKind::Flag), "Whether it is on."),
    ),
    (
      String::from("quality"),
      explained(
        field(quality()),
        "Quality of the picture, lowest first. It applies at the next start.",
      ),
    ),
    (
      String::from("preferred"),
      explained(optional(quality(), "the first that starts"), "Quality tried first."),
    ),
    (
      String::from("share"),
      explained(field(number(0.0, 1.0, false)), "Share of it."),
    ),
    (
      String::from("limit"),
      explained(optional(number(0.0, 360.0, true), "no limit"), "Most of it."),
    ),
    (
      String::from("widths"),
      explained(
        field(SettingKind::List {
          min: 0.5,
          max: 2.0,
          least: 1,
          most: 2,
        }),
        "Widths of it.",
      ),
    ),
    (
      String::from("tint"),
      explained(
        field(SettingKind::List {
          min: 0.0,
          max: 1.0,
          least: 3,
          most: 3,
        }),
        "Tint of it.",
      ),
    ),
    (
      String::from("key"),
      explained(
        optional(
          SettingKind::Supplied {
            list: String::from("keys"),
          },
          "the default",
        ),
        "Key of it.",
      ),
    ),
    (
      String::from("look"),
      SettingNode::Group(BTreeMap::from([
        (
          String::from("isBloomed"),
          explained(tuning(SettingKind::Flag), "Whether it glows."),
        ),
        (
          String::from("scale"),
          explained(
            tuning(number(0.0, 3.0, false)),
            "Size of the glow; 1 is the designed size.",
          ),
        ),
      ])),
    ),
  ]);

  assert_eq!(Settings::describe(), SettingNode::Group(expected));
}

#[test]
fn writes_a_field_s_kind_beside_its_bounds_explanation_none_and_audience() {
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
      "about": "Most of it.",
      "none": "no limit",
      "isTuning": false,
    }),
    "the kind flattened, as an editor reads a field by its `kind`"
  );
  assert_eq!(
    serde_json::to_value(described.find_field(["look", "isBloomed"])).unwrap(),
    json!({ "kind": "flag", "about": "Whether it glows.", "none": null, "isTuning": true })
  );
  assert_eq!(
    serde_json::to_value(described.find_field(["preferred"])).unwrap(),
    json!({
      "kind": "choice",
      "values": [
        { "value": "low", "about": "Blurred picture." },
        { "value": "ultra", "about": "Sharp picture, at a cost." },
      ],
      "about": "Quality tried first.",
      "none": "the first that starts",
      "isTuning": false,
    }),
    "each value with its explanation"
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
    key: None,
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

#[test]
fn lists_each_setting_by_its_keys_and_value_in_declared_order_leaving_one_skipped() {
  let entry = |keys: &[&'static str], value: Option<SettingValue>| SettingEntry {
    keys: keys.to_vec(),
    value,
  };

  assert_eq!(
    create_settings().list_settings(),
    [
      entry(&["isOn"], Some(SettingValue::Flag(true))),
      entry(&["quality"], Some(choice("ultra"))),
      entry(&["preferred"], None),
      entry(&["share"], Some(SettingValue::Fraction(0.5))),
      entry(&["limit"], Some(SettingValue::Whole(60))),
      entry(&["widths"], Some(SettingValue::List(vec![1.0, 1.5]))),
      entry(&["tint"], Some(SettingValue::List(vec![0.25, 0.5, 1.0]))),
      entry(&["key"], Some(choice("W"))),
      entry(&["look", "isBloomed"], Some(SettingValue::Flag(false))),
      entry(&["look", "scale"], Some(SettingValue::Fraction(2.0))),
    ]
  );
}

#[test]
fn reads_each_setting_by_the_keys_that_find_its_field_in_the_description() {
  let settings: Settings = create_settings();
  let described: SettingNode = Settings::describe();

  for SettingEntry { keys, value } in settings.list_settings() {
    assert!(
      described.find_field(keys.iter().copied()).is_some(),
      "{keys:?} described"
    );
    assert_eq!(settings.read_setting(&keys), Ok(value), "{keys:?}");
  }
}

#[test]
fn writes_a_typed_value_into_each_kind_and_unsets_an_optional_one() {
  let mut settings: Settings = create_settings();

  settings
    .write_setting(&["isOn"], Some(SettingValue::Flag(false)))
    .unwrap();
  settings.write_setting(&["quality"], Some(choice("low"))).unwrap();
  settings.write_setting(&["preferred"], Some(choice("ultra"))).unwrap();
  settings
    .write_setting(&["share"], Some(SettingValue::Whole(1)))
    .unwrap();
  settings.write_setting(&["limit"], None).unwrap();
  settings
    .write_setting(&["widths"], Some(SettingValue::List(vec![0.5])))
    .unwrap();
  settings
    .write_setting(&["tint"], Some(SettingValue::List(vec![1.0, 1.0, 1.0])))
    .unwrap();
  settings.write_setting(&["key"], Some(choice("Left Shift"))).unwrap();
  settings
    .write_setting(&["look", "scale"], Some(SettingValue::Fraction(0.5)))
    .unwrap();

  assert_eq!(
    settings,
    Settings {
      is_on: false,
      quality: Quality::Low,
      preferred: Some(Quality::High),
      share: 1.0,
      limit: None,
      widths: vec![0.5],
      tint: [1.0; 3],
      key: Some(String::from("Left Shift")),
      look: Look {
        is_bloomed: false,
        scale: 0.5,
      },
      seed: 7,
    }
  );

  settings
    .write_setting(&["limit"], Some(SettingValue::Fraction(30.0)))
    .unwrap();

  assert_eq!(settings.limit, Some(30), "a whole fraction is a whole number");
}

#[test]
fn refuses_keys_naming_no_setting_and_values_it_does_not_take_leaving_the_settings_as_they_were() {
  let mut settings: Settings = create_settings();
  let refusals: [(&[&str], Option<SettingValue>, SettingRefusal); 10] = [
    (
      &["nothing"],
      None,
      SettingRefusal::Unknown {
        key: String::from("nothing"),
      },
    ),
    (
      &["seed"],
      Some(SettingValue::Whole(1)),
      SettingRefusal::Unknown {
        key: String::from("seed"),
      },
    ),
    (&["look"], Some(SettingValue::Flag(true)), SettingRefusal::Group),
    (
      &["share", "more"],
      Some(SettingValue::Fraction(1.0)),
      SettingRefusal::PastValue {
        key: String::from("more"),
      },
    ),
    (&["share"], None, SettingRefusal::NotOptional),
    (&["quality"], None, SettingRefusal::NotOptional),
    (
      &["isOn"],
      Some(choice("on")),
      SettingRefusal::Kind { expected: "a flag" },
    ),
    (
      &["preferred"],
      Some(choice("medium")),
      SettingRefusal::Choice {
        value: String::from("medium"),
      },
    ),
    (
      &["limit"],
      Some(SettingValue::Fraction(1.5)),
      SettingRefusal::NotWhole { value: 1.5 },
    ),
    (
      &["tint"],
      Some(SettingValue::List(vec![1.0])),
      SettingRefusal::Length { length: 3, given: 1 },
    ),
  ];

  for (keys, value, refusal) in refusals {
    assert_eq!(settings.write_setting(keys, value), Err(refusal), "{keys:?}");
  }

  assert_eq!(settings, create_settings());
  assert_eq!(
    settings.write_setting(&["limit"], Some(SettingValue::Whole(-1))),
    Err(SettingRefusal::Range { value: -1 })
  );
  assert_eq!(settings.read_setting(&[]), Err(SettingRefusal::Group));
}

#[test]
fn sets_a_value_held_to_its_bounds_and_answers_what_it_now_holds() {
  let mut settings: Settings = create_settings();

  assert_eq!(
    settings.set_setting(&["limit"], Some(SettingValue::Whole(1000))),
    Ok(Some(SettingValue::Whole(360)))
  );
  assert_eq!(
    settings.set_setting(&["look", "scale"], Some(SettingValue::Fraction(f32::NAN))),
    Ok(Some(SettingValue::Fraction(0.0))),
    "not a number is the least"
  );
}
