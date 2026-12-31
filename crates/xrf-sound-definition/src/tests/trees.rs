use std::path::PathBuf;

use xrf_definition::DefinitionIssues;
use xrf_error::{XrfError, XrfResult};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::definition::SoundDefinitions;
use crate::settings::SoundSettings;

const RULE: &str = "[sound_rule.music]\ndirectory = music\n";
const PRESET: &str = "[sound_preset.gunshot]\nmin_distance = 5\nnoise_distance = 55\n";

/// Settings that a recording holds itself.
const OWN: SoundSettings = SoundSettings {
  min_distance: 2.0,
  max_distance: 40.0,
  volume: 0.5,
  noise_distance: 30.0,
  is_occluded: false,
};

/// Mounts a tree of its own for a test, called `name`.
fn mount(name: &str, files: &[(&str, &str)]) -> XraySearch {
  let root: PathBuf = GeneratedTree::fill(&format!("sound_definitions/{name}"), files).expect("the tree is written");
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root).expect("the tree mounts");

  XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all())
}

/// Returns the settings of `sound` in the tree of `search`, and the issues of the file beside it.
fn resolve(search: &XraySearch, sound: &str) -> (SoundSettings, Vec<String>) {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layer = SoundDefinitions::read_layer(search).expect("the files read");
  let definitions: SoundDefinitions = SoundDefinitions::read(&[layer], &mut issues);

  assert!(issues.is_empty(), "{issues:?}");

  let settings: SoundSettings = definitions
    .resolve(search, sound, &mut issues, || Ok(OWN))
    .expect("the sound resolves");

  (settings, issues.iter().map(ToString::to_string).collect())
}

#[test]
fn reads_the_files_of_the_sounds_at_any_depth_and_no_others() {
  let search: XraySearch = mount(
    "layer",
    &[
      ("definitions/items.ltx", ""),
      ("definitions/sounds/presets.LTX", PRESET),
      ("definitions/sounds/notes.txt", ""),
      ("definitions/sounds/weapons/ak74.ltx", ""),
      ("definitions/sounds_old/ak74.ltx", ""),
    ],
  );
  let paths: Vec<String> = SoundDefinitions::read_layer(&search)
    .expect("the files read")
    .files
    .into_iter()
    .map(|file| file.path)
    .collect();

  assert_eq!(
    paths,
    [
      "definitions\\sounds\\presets.ltx",
      "definitions\\sounds\\weapons\\ak74.ltx"
    ]
  );
}

#[test]
fn a_recordings_own_settings_count_only_where_nothing_is_declared() {
  let beside: (&str, &str) = ("sounds/shot.ltx", "volume = 0.8\n");
  let plain: XraySearch = mount("plain", &[beside]);
  let declared: XraySearch = mount("declared", &[("definitions/sounds/rules.ltx", RULE), beside]);

  assert_eq!(resolve(&plain, "other").0, OWN);
  assert_eq!(resolve(&plain, "shot").0, SoundSettings { volume: 0.8, ..OWN });
  assert_eq!(resolve(&declared, "other").0, SoundSettings::default());
  assert_eq!(
    resolve(&declared, "Shot").0,
    SoundSettings {
      volume: 0.8,
      ..SoundSettings::default()
    }
  );
}

#[test]
fn sounds_and_presets_leave_a_recording_its_own_settings() {
  let sound: &str = "[sound.shot]\nfiles = sounds\\shot.ogg\npreset = gunshot\n";
  let search: XraySearch = mount(
    "no-rules",
    &[
      ("definitions/sounds/presets.ltx", PRESET),
      ("definitions/sounds/sounds.ltx", sound),
      ("sounds/beside.ltx", "preset = gunshot\n"),
    ],
  );

  assert_eq!(resolve(&search, "shot").0, OWN);
  assert_eq!(
    resolve(&search, "beside").0,
    SoundSettings {
      min_distance: 5.0,
      noise_distance: 55.0,
      ..SoundSettings::default()
    }
  );
}

#[test]
fn a_file_beside_a_sound_that_is_refused_sets_nothing() {
  let search: XraySearch = mount(
    "refused",
    &[
      ("definitions/sounds/rules.ltx", RULE),
      ("sounds/shot.ltx", "volume = -1\nmin_distance = 9\n"),
    ],
  );
  let (settings, issues) = resolve(&search, "shot");

  assert_eq!(settings, SoundSettings::default());
  assert_eq!(issues.len(), 1);
  assert!(
    issues[0].starts_with("sounds\\shot.ltx:1: failure: volume: "),
    "{issues:?}"
  );
}

#[test]
fn a_file_beside_a_sound_that_cannot_be_read_sets_nothing() {
  let search: XraySearch = mount("unreadable", &[("sounds/shot.ltx", "volume = 0.8\n")]);
  let file: PathBuf = search
    .find("sounds\\shot.ltx")
    .expect("a logical path")
    .and_then(|asset| asset.to_physical_path())
    .expect("a loose file");

  // The snapshot still lists it.
  xrf_fs::remove_file(file).expect("the file is removed");

  let (settings, issues) = resolve(&search, "shot");

  assert_eq!(settings, OWN);
  assert_eq!(issues.len(), 1);
  assert!(
    issues[0].starts_with("sounds\\shot.ltx:1: failure: cannot be read: "),
    "{issues:?}"
  );
}

#[test]
fn a_recording_that_does_not_read_matters_only_where_nothing_is_declared() {
  let resolve = |search: &XraySearch| -> XrfResult<SoundSettings> {
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    SoundDefinitions::read(&[SoundDefinitions::read_layer(search)?], &mut issues).resolve(
      search,
      "shot",
      &mut issues,
      || Err(XrfError::invalid("no comment")),
    )
  };

  assert!(resolve(&mount("unread", &[("sounds/shot.ogg", "")])).is_err());
  assert_eq!(
    resolve(&mount("unread-declared", &[("definitions/sounds/rules.ltx", RULE)])).expect("the sound resolves"),
    SoundSettings::default()
  );
}

#[test]
fn a_file_beside_a_sound_that_names_a_preset_of_refused_files_sets_nothing_and_is_not_blamed() {
  for (name, refused) in [
    ("refused-beside", "[sound_rule.a]\nvolume = 1\n"),
    ("broken-beside", "[[sound_rule.a\n"),
  ] {
    let search: XraySearch = mount(
      name,
      &[
        ("definitions/sounds/presets.ltx", PRESET),
        ("definitions/sounds/refused.ltx", refused),
        ("sounds/shot.ltx", "preset = gunshot\n"),
      ],
    );
    let layer = SoundDefinitions::read_layer(&search).expect("the files read");
    let definitions: SoundDefinitions = SoundDefinitions::read(&[layer], &mut DefinitionIssues::default());
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    assert_eq!(
      definitions
        .resolve(&search, "shot", &mut issues, || Ok(OWN))
        .expect("the recording's own settings count"),
      OWN,
      "{name}"
    );
    assert!(issues.is_empty(), "{name}: {issues:?}");
  }
}
