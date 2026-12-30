use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;

fn find_entry(settings: &GameSettings, path: &str) -> GameSettingEntry {
  settings
    .get_entries()
    .into_iter()
    .find(|entry| entry.path == path)
    .unwrap_or_else(|| panic!("{path} listed"))
}

#[test]
fn lists_every_setting_by_its_snake_case_path() {
  let entries: Vec<GameSettingEntry> = GamePreset::High.get_settings().get_entries();

  assert!(entries.windows(2).all(|pair| pair[0].path < pair[1].path));
  assert!(entries.iter().all(|entry| !entry.path.contains(char::is_uppercase)));
  assert!(entries.iter().any(|entry| entry.path == "view.shadows.resolution"));
  assert!(entries.iter().any(|entry| entry.path == "window.mode"));
  assert!(entries.iter().any(|entry| entry.path == "input.lookout_toggle"));
}

#[test]
fn takes_back_every_value_it_lists_unchanged() {
  for preset in GamePreset::ALL {
    let settings: GameSettings = preset.get_settings();

    for entry in settings.get_entries() {
      let mut set: GameSettings = settings.clone();

      assert_eq!(set.set_entry(&entry.path, &entry.value).as_ref(), Ok(&entry));
      assert_eq!(set, settings, "{} = {}", entry.path, entry.value);
    }
  }
}

#[test]
fn holds_a_key_for_any_action_by_its_path_and_lists_those_that_have_one() {
  let mut settings: GameSettings = GameSettings::default();
  let mut set = |path: &str, value: &str| settings.set_entry(path, value).expect("a binding");

  assert_eq!(set("input.bindings.draw_tool", " Left Shift ").value, "Left Shift");
  assert_eq!(set("input.bindingsSecondary.sprintToggle", "X").value, "X");
  set("input.bindings.forward", "Up");
  assert_eq!(set("input.bindings.forward", "none").value, "none");

  let listed: Vec<String> = settings
    .get_entries()
    .into_iter()
    .filter(|entry| entry.path.starts_with("input.bindings"))
    .map(|entry| format!("{} = {}", entry.path, entry.value))
    .collect();

  assert_eq!(
    listed,
    [
      "input.bindings.draw_tool = Left Shift",
      "input.bindings_secondary.sprint_toggle = X"
    ]
  );

  for path in [
    "input.bindings",
    "input.bindings.",
    "input.bindings.two words",
    "input.bindings.Forward",
  ] {
    assert!(settings.set_entry(path, "W").is_err(), "'{path}' is no binding");
  }
}

#[test]
fn writes_a_fraction_as_it_was_typed_not_widened() {
  let mut settings: GameSettings = GameSettings::default();

  settings.set_entry("upscaling.sharpening", "0.7").expect("a sharpening");

  assert_eq!(find_entry(&settings, "upscaling.sharpening").value, "0.7");
}

#[test]
fn answers_a_setting_as_it_now_reads_held_to_its_bounds_by_its_snake_case_path() {
  let mut settings: GameSettings = GameSettings::default();

  assert_eq!(
    settings.set_entry("view.shadows.swayCascades", "9"),
    Ok(GameSettingEntry {
      path: String::from("view.shadows.sway_cascades"),
      value: String::from("4"),
    })
  );
  assert_eq!(settings.view.shadows.sway_cascades, 4);
}

#[test]
fn writes_the_adapter_as_one_word() {
  let mut settings: GameSettings = GameSettings::default();

  assert_eq!(find_entry(&settings, "render.gpu").value, "none");

  settings.set_entry("render.gpu", "10DE:2684").expect("an adapter");

  assert_eq!(find_entry(&settings, "render.gpu").value, "10de:2684");
  assert!(
    settings.set_entry("render.gpu.vendor", "4318").is_err(),
    "no longer two settings"
  );
}

#[test]
fn sets_one_setting_and_refuses_what_it_does_not_take_leaving_the_settings_as_they_were() {
  let mut settings: GameSettings = GameSettings::default();

  settings
    .set_entry("view.shadows.resolution", "1024")
    .expect("a resolution");

  assert_eq!(settings.view.shadows.resolution, 1024);

  let before: GameSettings = settings.clone();

  for (path, value, reason) in [
    ("view.shadows.nothing", "1", "the settings hold no 'nothing' there"),
    (
      "view.shadows",
      "1",
      "it names a group, not one value: name one of its fields",
    ),
    ("view.shadows.resolution", "high", "'high' is no number"),
    ("view.display_transform", "aces", "'aces' is none of its choices"),
    ("view.shadows.sway_cascades", "2.5", "'2.5' is no whole number"),
    ("view.shadows.sway_cascades", "none", "'none' is no number"),
  ] {
    assert_eq!(
      settings.set_entry(path, value),
      Err(String::from(reason)),
      "{path} = {value}"
    );
  }

  assert_eq!(settings, before);
}
