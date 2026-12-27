use crate::{SettingChoice, SettingField, SettingKind, SettingNumber, SettingValue, SettingWords};

fn parse(kind: SettingKind, text: &str) -> Result<Option<SettingValue>, String> {
  SettingWords::parse(&SettingField::from(kind), text)
}

fn number(is_integer: bool) -> SettingKind {
  SettingKind::Number(SettingNumber {
    min: 0.0,
    max: 100.0,
    is_integer,
    recommended: None,
    wasted_above: None,
  })
}

fn transform() -> SettingKind {
  SettingKind::Choice {
    values: ["none", "agx", "pbrNeutral"]
      .map(|value| SettingChoice {
        value: String::from(value),
        about: String::new(),
      })
      .to_vec(),
  }
}

fn list() -> SettingKind {
  SettingKind::List {
    min: 0.0,
    max: 1000.0,
    least: 1,
    most: 4,
  }
}

fn choice(value: &str) -> Option<SettingValue> {
  Some(SettingValue::Choice(String::from(value)))
}

#[test]
fn reads_a_flag_as_ltx_writes_one_in_any_case() {
  for (text, is_on) in [
    ("true", true),
    ("ON", true),
    ("yes", true),
    ("1", true),
    ("Off", false),
    ("0", false),
  ] {
    assert_eq!(
      parse(SettingKind::Flag, text),
      Ok(Some(SettingValue::Flag(is_on))),
      "{text}"
    );
  }

  assert_eq!(
    parse(SettingKind::Flag, "maybe"),
    Err(String::from("'maybe' is no flag: write true or false"))
  );
}

#[test]
fn reads_a_choice_in_snake_case_or_as_stored_leaving_one_it_does_not_take_for_the_access() {
  assert_eq!(parse(transform(), "pbr_neutral"), Ok(choice("pbrNeutral")));
  assert_eq!(parse(transform(), "pbrNeutral"), Ok(choice("pbrNeutral")));
  assert_eq!(parse(transform(), " agx "), Ok(choice("agx")), "trimmed");
  assert_eq!(parse(transform(), "aces"), Ok(choice("aces")));
  assert_eq!(
    SettingWords::format(&transform(), choice("pbrNeutral").as_ref()),
    "pbr_neutral"
  );
}

#[test]
fn reads_none_as_unset_only_where_the_setting_may_be_unset() {
  let limit: SettingField = SettingField {
    none: Some(String::from("no limit")),
    ..SettingField::from(number(true))
  };

  assert_eq!(SettingWords::parse(&limit, "None"), Ok(None));
  assert_eq!(SettingWords::parse(&limit, "60"), Ok(Some(SettingValue::Whole(60))));
  assert_eq!(
    parse(transform(), "none"),
    Ok(choice("none")),
    "a choice's own value where it may not be unset"
  );
  assert_eq!(parse(number(true), "none"), Err(String::from("'none' is no number")));
}

#[test]
fn reads_whole_numbers_fractions_and_lists_refusing_text_that_is_none() {
  assert_eq!(parse(number(true), "3"), Ok(Some(SettingValue::Whole(3))));
  assert_eq!(
    parse(number(true), "300.0"),
    Ok(Some(SettingValue::Fraction(300.0))),
    "a whole number as a whole-valued fraction field writes it, held by the access"
  );
  assert_eq!(parse(number(false), "0.5"), Ok(Some(SettingValue::Fraction(0.5))));
  assert_eq!(parse(number(false), "1"), Ok(Some(SettingValue::Fraction(1.0))));
  assert_eq!(parse(number(false), "NaN"), Err(String::from("'NaN' is no number")));
  assert_eq!(
    parse(list(), "12, 40,, 140 "),
    Ok(Some(SettingValue::List(vec![12.0, 40.0, 140.0])))
  );
  assert_eq!(parse(list(), "12, far"), Err(String::from("'far' is no number")));
}

#[test]
fn reads_and_writes_a_supplied_choice_as_its_word() {
  let kind: SettingKind = SettingKind::Supplied {
    list: String::from("keys"),
  };

  assert_eq!(parse(kind.clone(), "Left Shift"), Ok(choice("Left Shift")));
  assert_eq!(
    SettingWords::format(&kind, choice("leftShift").as_ref()),
    "leftShift",
    "never re-cased"
  );
}

#[test]
fn writes_a_fraction_in_its_shortest_text() {
  let kind: SettingKind = number(false);
  let format = |value: f32| SettingWords::format(&kind, Some(&SettingValue::Fraction(value)));

  assert_eq!(format(1.0), "1");
  assert_eq!(format(63.0), "63");
  assert_eq!(format(1.9), "1.9");
  assert_eq!(format(0.7), "0.7");
  assert_eq!(format(0.00001), "0.00001");
  assert_eq!(SettingWords::format(&kind, None), "none");
}

#[test]
fn writes_a_stored_name_in_snake_case_and_back() {
  for (stored, written) in [("fieldOfView", "field_of_view"), ("yaw", "yaw")] {
    assert_eq!(SettingWords::format_snake_case(stored), written);
    assert_eq!(SettingWords::format_camel_case(written), stored);
  }
}
