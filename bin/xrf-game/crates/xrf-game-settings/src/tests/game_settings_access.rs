use serde_json::Value;
use xrf_setting_schema::{
  SettingEntry, SettingField, SettingNode, SettingRefusal, SettingSchema, SettingValue, SettingWords,
};

use crate::game_preset::GamePreset;
use crate::game_settings::GameSettings;

/// A value as the settings serialize it: a whole number as JSON's, a fraction widened as JSON widens an `f32`.
fn format_json(value: Option<&SettingValue>) -> Value {
  match value {
    None => Value::Null,
    Some(SettingValue::Flag(is_on)) => Value::Bool(*is_on),
    Some(SettingValue::Whole(value)) => Value::from(*value),
    Some(SettingValue::Fraction(value)) => Value::from(f64::from(*value)),
    Some(SettingValue::Choice(value)) => Value::String(value.clone()),
    Some(SettingValue::List(values)) => values.iter().map(|value| Value::from(f64::from(*value))).collect(),
  }
}

/// Adds the keys of every value under `node` that is not a group to `leaves`, a list one value.
fn collect_leaves(node: &Value, keys: &mut Vec<String>, leaves: &mut Vec<Vec<String>>) {
  match node {
    Value::Object(group) => {
      for (key, value) in group {
        keys.push(key.clone());
        collect_leaves(value, keys, leaves);
        keys.pop();
      }
    }
    _ => leaves.push(keys.clone()),
  }
}

#[test]
fn lists_every_value_the_settings_serialize_under_its_keys_as_serialized() {
  let settings: GameSettings = GamePreset::Ultra.get_settings();
  let tree: Value = serde_json::to_value(&settings).unwrap();
  let mut leaves: Vec<Vec<String>> = Vec::new();
  let mut listed: Vec<Vec<String>> = Vec::new();

  collect_leaves(&tree, &mut Vec::new(), &mut leaves);

  for SettingEntry { keys, value } in settings.list_settings() {
    let held: &Value = keys.iter().fold(&tree, |node, key| &node[*key]);

    assert_eq!(format_json(value.as_ref()), *held, "{keys:?}");
    listed.push(keys.iter().map(|key| String::from(*key)).collect());
  }

  leaves.sort();
  listed.sort();

  assert_eq!(listed, leaves, "an unset adapter serializes as one value");
}

// A whole-valued fraction is written plainly (`300`) and may read back as a whole number, which sets the same value.
#[test]
fn reads_every_setting_back_from_the_words_it_is_written_in() {
  let described: SettingNode = GameSettings::describe();

  for preset in GamePreset::ALL {
    let settings: GameSettings = preset.get_settings();

    for SettingEntry { keys, value } in settings.list_settings() {
      let field: &SettingField = described.find_field(keys.iter().copied()).expect("described");
      let text: String = SettingWords::format(&field.kind, value.as_ref());
      let mut written: GameSettings = settings.clone();

      written
        .write_setting(&keys, SettingWords::parse(field, &text).expect("the words read"))
        .expect("the words write");

      assert_eq!(written.read_setting(&keys), Ok(value), "{keys:?} = {text}");
    }
  }
}

#[test]
fn sets_every_setting_by_its_text_as_by_its_typed_value() {
  let start: GameSettings = GamePreset::High.get_settings();
  let mut target: GameSettings = GamePreset::Ultra.get_settings();

  target.input.bindings.forward = Some(String::from("Up"));
  target.window.width = 1280;
  target.render.gpu = start.render.gpu;

  let target: GameSettings = target;
  let mut every: GameSettings = start.clone();

  for entry in target.get_entries() {
    let keys: Vec<String> = GameSettings::list_keys(&entry.path);
    let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
    let mut typed: GameSettings = start.clone();
    let mut by_text: GameSettings = start.clone();

    typed.set_setting(&keys, target.read_setting(&keys).unwrap()).unwrap();
    by_text.set_entry(&entry.path, &entry.value).unwrap();
    every.set_entry(&entry.path, &entry.value).unwrap();

    assert_eq!(by_text, typed, "{} = {}", entry.path, entry.value);
  }

  assert_eq!(every, target, "every setting set");
}

#[test]
fn sets_the_adapter_as_the_one_word_its_vendor_and_device_make() {
  let mut settings: GameSettings = GameSettings::default();
  let word: SettingValue = SettingValue::Choice(String::from("10de:2684"));

  settings.write_setting(&["render", "gpu"], Some(word.clone())).unwrap();

  assert_eq!(
    settings.render.gpu.map(|gpu| [gpu.vendor, gpu.device]),
    Some([0x10de, 0x2684])
  );
  assert_eq!(settings.read_setting(&["render", "gpu"]), Ok(Some(word)));
  assert_eq!(
    settings.write_setting(&["render", "gpu", "vendor"], None),
    Err(SettingRefusal::PastValue {
      key: String::from("vendor"),
    }),
    "no longer two settings"
  );
}
