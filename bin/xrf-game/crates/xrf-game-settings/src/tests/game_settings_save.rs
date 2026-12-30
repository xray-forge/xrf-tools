use std::path::PathBuf;

use xrf_testing::GeneratedResources;

use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;

fn create_file(name: &str) -> PathBuf {
  GeneratedResources::path(&format!("game/settings-{name}/settings.ltx"))
}

fn change(path: &str, value: &str) -> GameSettingEntry {
  GameSettingEntry {
    path: String::from(path),
    value: String::from(value),
  }
}

fn find_value(path: &str) -> String {
  GamePreset::High
    .get_settings()
    .get_entries()
    .into_iter()
    .find(|entry| entry.path == path)
    .expect("a setting")
    .value
}

fn create_changed() -> GameSettings {
  let mut settings: GameSettings = GamePreset::High.get_settings();

  settings
    .set_entry("view.shadows.resolution", "1024")
    .expect("a resolution");
  settings.set_entry("view.grass.is_shadowed", "false").expect("a flag");
  settings
}

fn write_file(name: &str, text: &str) -> PathBuf {
  let file: PathBuf = create_file(name);

  xrf_fs::create_dir_all(file.parent().expect("a directory")).expect("a directory made");
  xrf_fs::write(&file, text).expect("a file written");

  file
}

fn save_over(name: &str, text: &str, changes: &[GameSettingEntry]) -> String {
  let file: PathBuf = write_file(name, text);

  GameSettings::save_changes(std::slice::from_ref(&file), changes).expect("saved");

  let saved: String = xrf_fs::read_to_string(&file).expect("a file read");
  let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));

  saved
}

#[test]
fn a_binding_is_written_and_its_line_goes_as_the_trees_key_applies_again() {
  let bound: &str = "[settings]\npreset = high\n\n[input.bindings]\n; mine\ndraw_tool = T\nforward = Up\n";

  assert_eq!(
    save_over("bound", bound, &[change("input.bindings.back", "Down")]),
    format!("{bound}back = Down\n")
  );
  assert_eq!(
    save_over("unbound", bound, &[change("input.bindings.forward", "none")]),
    bound.replace("forward = Up\n", "")
  );
}

#[test]
fn a_binding_taken_away_where_its_section_inherits_it_is_said_outright() {
  let bound: &str = "[mine]\nforward = Up\n\n[input.bindings]:mine\nforward = Down\n";

  assert_eq!(
    save_over("unbound-inherited", bound, &[change("input.bindings.forward", "none")]),
    bound.replace("Down", "none")
  );
}

#[test]
fn a_new_file_names_the_preset_and_only_what_differs_from_it() {
  let file: PathBuf = create_file("new");

  GameSettings::save_changes(
    std::slice::from_ref(&file),
    &[
      change("view.shadows.resolution", "1024"),
      change("view.grass.is_shadowed", "false"),
      change("render.gpu", "10de:2684"),
      // The preset's value.
      change("view.shadows.cascades", &find_value("view.shadows.cascades")),
    ],
  )
  .expect("saved");

  assert_eq!(
    xrf_fs::read_to_string(&file).expect("a file read"),
    "[settings]\r\npreset = high\r\n\r\n[render]\r\ngpu = 10de:2684\r\n\r\n[view.grass]\r\nis_shadowed = \
     false\r\n\r\n[view.shadows]\r\nresolution = 1024\r\n"
  );

  let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));
}

#[test]
fn a_save_changes_its_settings_in_their_lines_and_leaves_the_rest_as_typed() {
  assert_eq!(
    save_over(
      "typed",
      "; mine\n[settings]\npreset = high\n\n[view.shadows]\nresolution = 2048 ; sharp enough\nno_such_setting = 1\n\n\
       [from.a.mod]\nkey = kept\n",
      &[
        change("view.shadows.resolution", "1024"),
        change("window.width", "1600")
      ],
    ),
    "; mine\n[settings]\npreset = high\n\n[view.shadows]\nresolution = 1024 ; sharp enough\nno_such_setting = 1\n\n\
     [from.a.mod]\nkey = kept\n\n[window]\nwidth = 1600\n"
  );
}

#[test]
fn a_setting_put_back_to_its_presets_value_leaves_the_file_to_follow_the_preset() {
  assert_eq!(
    save_over(
      "reset",
      "[settings]\npreset = high\n\n[view.shadows]\n; mine\nresolution = 512\n",
      &[change(
        "view.shadows.resolution",
        &find_value("view.shadows.resolution")
      )],
    ),
    "[settings]\npreset = high\n\n[view.shadows]\n; mine\n"
  );
}

#[test]
fn a_setting_put_back_where_its_section_inherits_another_is_said_outright() {
  let value: String = find_value("window.width");

  for own in ["", "width = 1600\n"] {
    assert_eq!(
      save_over(
        "inherited",
        &format!("[base]\nwidth = 1280\n\n[window]:base\n{own}"),
        &[change("window.width", &value)],
      ),
      format!("[base]\nwidth = 1280\n\n[window]:base\nwidth = {value}\n")
    );
  }
}

#[test]
fn a_setting_is_changed_where_the_file_says_it_however_it_is_spelled() {
  assert_eq!(
    save_over(
      "spelled",
      "[Render]\ntextureQuality = low\n\n[view]\nshadows.resolution = 2048\n",
      &[
        change("render.texture_quality", "medium"),
        change("view.shadows.resolution", "1024")
      ],
    ),
    "[Render]\ntextureQuality = medium\n\n[view]\nshadows.resolution = 1024\n"
  );
}

#[test]
fn a_file_that_does_not_read_is_left_as_it_is() {
  for (name, text) in [
    ("broken", "[settings\npreset = high\n"),
    ("twice", "[window]\nwidth = 1280\n\n[window]\nheight = 720\n"),
  ] {
    let file: PathBuf = write_file(name, text);
    let error: String = GameSettings::save_changes(std::slice::from_ref(&file), &[change("window.width", "1600")])
      .expect_err("a file that does not read")
      .to_string();

    assert!(error.contains("settings.ltx"), "{error}");
    assert_eq!(xrf_fs::read_to_string(&file).expect("a file read"), text);

    let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));
  }
}

#[test]
fn a_group_an_included_file_declares_is_not_declared_again() {
  let text: &str = "#include \"window.ltx\"\n";
  let file: PathBuf = write_file("included", text);

  xrf_fs::write(file.with_file_name("window.ltx"), "[window]\nheight = 720\n").expect("a file written");

  assert!(GameSettings::save_changes(std::slice::from_ref(&file), &[change("window.width", "1600")]).is_err());
  assert_eq!(xrf_fs::read_to_string(&file).expect("a file read"), text);

  let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));
}

#[test]
fn saves_changes_over_the_files_own_settings_and_reads_them_back() {
  let file: PathBuf = create_file("over");

  GameSettings::save_changes(
    std::slice::from_ref(&file),
    &[change("view.shadows.resolution", "1024")],
  )
  .expect("saved");
  // Only the given changes are saved, never the run's arguments.
  let run: GameSettings = GameSettings::load(
    std::slice::from_ref(&file),
    None,
    &[String::from("view.grass.radius=100")],
  )
  .settings;

  assert_eq!(run.view.shadows.resolution, 1024);
  assert!((run.view.grass.radius - 100.0).abs() < 1e-6);

  let written: PathBuf = GameSettings::save_changes(
    std::slice::from_ref(&file),
    &[change("view.grass.is_shadowed", "false")],
  )
  .expect("saved");
  let read: GameSettings = GameSettings::load(std::slice::from_ref(&file), None, &[]).settings;
  let expected: GameSettings = create_changed();

  assert_eq!(written, file);
  assert_eq!(read, expected);

  let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));
}

#[test]
fn saves_a_volume_and_reads_it_back_under_a_runs_own_argument() {
  let file: PathBuf = create_file("volumes");

  GameSettings::save_changes(std::slice::from_ref(&file), &[change("audio.volumes.music", "0.5")]).expect("saved");

  let read: GameSettings = GameSettings::load(
    std::slice::from_ref(&file),
    None,
    &[String::from("audio.volumes.world=3")],
  )
  .settings;
  let text: String = xrf_fs::read_to_string(&file).expect("written");

  assert!(text.contains("[audio.volumes]"), "{text}");
  assert!((read.audio.volumes.music - 0.5).abs() < 1e-6);
  assert!((read.audio.volumes.world - 1.0).abs() < 1e-6, "held to full");
  assert!((read.audio.volumes.master - 1.0).abs() < 1e-6);

  let _ = xrf_fs::remove_dir_all(file.parent().expect("a directory"));
}
