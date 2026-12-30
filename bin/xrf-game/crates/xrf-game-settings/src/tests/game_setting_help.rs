use crate::game_setting_help::GameSettingHelp;

/// Lists the lines after the setting's explanation.
fn list_lines(path: &str) -> Vec<String> {
  GameSettingHelp::list_lines(path).expect("a setting").split_off(1)
}

#[test]
fn opens_with_the_setting_s_explanation() {
  assert_eq!(
    GameSettingHelp::list_lines("audio.volumes.music"),
    Some(vec![
      String::from("A level's music tracks."),
      String::from("a number, held from 0 to 1"),
    ])
  );
}

#[test]
fn says_a_whole_number_is_held_between_the_bounds_its_schema_describes() {
  assert_eq!(
    list_lines("view.shadows.sway_cascades"),
    ["a whole number, held from 0 to 4"]
  );
  assert_eq!(list_lines("world.grass.benders"), ["a whole number, held from 1 to 15"]);
  assert_eq!(list_lines("window.width"), ["a whole number, held from 640 to 16384"]);
}

#[test]
fn says_a_fraction_is_held_between_its_bounds_as_the_console_writes_a_fraction() {
  assert_eq!(list_lines("audio.volumes.master"), ["a number, held from 0 to 1"]);
  assert_eq!(list_lines("audio.background"), ["a number, held from 0 to 1"]);
  assert_eq!(list_lines("input.sensitivity"), ["a number, held from 0.00001 to 0.1"]);
}

#[test]
fn says_what_a_flag_a_list_and_a_choice_take_its_words_as_the_settings_file_writes_them() {
  assert_eq!(
    list_lines("render.is_gpu_timed"),
    ["a flag: true or false (on, off, yes, no, 1 and 0 too)"]
  );
  assert_eq!(
    list_lines("view.shadows.cascades"),
    ["a list, its values separated by commas, replaced whole"]
  );
  assert_eq!(
    list_lines("window.mode"),
    [
      "one of:",
      "  windowed - Framed, movable and resizable window at the configured size.",
      "  fullscreen - Borderless window over the whole display in its mode."
    ]
  );
}

#[test]
fn says_what_none_means_for_an_optional_number_or_choice() {
  assert_eq!(
    list_lines("render.frame_rate.background_limit"),
    ["a whole number, held from 0 to 360", "or none: the foreground limit"]
  );
  assert_eq!(
    list_lines("render.backend").last().map(String::as_str),
    Some("or none: the first that starts"),
    "after the words"
  );
}

#[test]
fn says_a_supplied_choice_comes_from_the_list_the_game_supplies() {
  assert_eq!(
    list_lines("render.gpu"),
    ["one of the gpus the game lists", "or none: the one the backend picks"]
  );
  assert_eq!(
    list_lines("input.bindings_secondary.quick_use_1"),
    ["one of the keys the game lists", "or none: the tree's binding"]
  );
}

#[test]
fn tells_nothing_of_a_group_or_an_unknown_path() {
  assert_eq!(GameSettingHelp::list_lines("view.shadows"), None);
  assert_eq!(GameSettingHelp::list_lines("view.shadows.nothing"), None);
}
