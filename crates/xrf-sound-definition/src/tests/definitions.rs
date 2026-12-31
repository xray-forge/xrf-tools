use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionIssues, DefinitionLayer, DefinitionSource};

use crate::definition::{SoundDefinitionWriter, SoundDefinitions};
use crate::rule::{SoundDirectory, SoundMask, SoundRule, SoundRuleScope};
use crate::settings::{SoundSettings, SoundSettingsOverride};

const GUNSHOT: &str = "[sound_preset.gunshot]\nmin_distance = 5\nis_occluded = false\n";

fn source(path: &str, text: &str) -> DefinitionSource {
  DefinitionSource {
    path: String::from(path),
    bytes: text.as_bytes().to_vec(),
  }
}

/// Reads `layers`, the text of one file each, and returns the issues as lines.
fn read(layers: &[&str]) -> (Option<SoundDefinitions>, Vec<String>) {
  let layers: Vec<DefinitionLayer> = layers
    .iter()
    .map(|text| DefinitionLayer {
      files: vec![source("a.ltx", text)],
    })
    .collect();
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let definitions: SoundDefinitions = SoundDefinitions::read(&layers, &mut issues);
  let definitions: Option<SoundDefinitions> = (issues.count_failures() == 0).then_some(definitions);

  (definitions, issues.iter().map(ToString::to_string).collect())
}

/// Reads `layers`, which have no issue.
fn read_valid(layers: &[&str]) -> SoundDefinitions {
  let (definitions, issues) = read(layers);

  assert_eq!(issues, Vec::<String>::new());

  definitions.unwrap()
}

/// Returns the issues of `text`, which is refused.
fn refuse(text: &str) -> Vec<String> {
  let (definitions, issues) = read(&[text]);

  assert!(definitions.is_none(), "{text}");

  issues
}

#[test]
fn presets_and_rules_give_a_sound_its_settings() {
  let definitions: SoundDefinitions = read_valid(&[&format!(
    "{GUNSHOT}\n[sound_rule.ak74]\ndirectory = weapons\\ak74\npreset = gunshot\n\n\
     [sound_rule.reload]\nfiles = weapons\\ak74\\reload*, \"weapons\\ak74\\draw, slow\"\nvolume = 0.5\n"
  )]);
  let gunshot: SoundSettings = SoundSettings {
    min_distance: 5.0,
    is_occluded: false,
    ..SoundSettings::default()
  };
  let resolve = |sound: &str| definitions.table.resolve(sound, None).unwrap();

  assert_eq!(resolve("weapons\\ak74\\shot"), gunshot);
  assert_eq!(
    resolve("weapons\\ak74\\reload_1"),
    SoundSettings { volume: 0.5, ..gunshot }
  );
  assert_eq!(resolve("weapons\\ak74\\draw, slow").volume, 0.5);
  assert_eq!(resolve("music\\outro"), SoundSettings::default());
}

#[test]
fn a_later_layer_changes_a_rule() {
  let definitions: SoundDefinitions = read_valid(&[
    "[sound_rule.ak74]\ndirectory = weapons\\ak74\nvolume = 0.5\nmin_distance = 2\n",
    "![sound_rule.ak74]\nvolume = 0.7\n",
  ]);
  let settings: SoundSettings = definitions.table.resolve("weapons\\ak74\\shot", None).unwrap();

  assert_eq!((settings.volume, settings.min_distance), (0.7, 2.0));
}

#[test]
fn a_rule_has_either_a_directory_or_files() {
  assert_eq!(
    refuse(
      "[sound_rule.none]\nvolume = 1\n\n\
       [sound_rule.both]\ndirectory = weapons\nfiles = weapons\\shot\n"
    ),
    [
      "a.ltx:1: failure: [sound_rule.none]: is for no sound: write its 'directory' or its 'files'",
      "a.ltx:6: failure: [sound_rule.both] files: stands beside 'directory': a rule has one of the two",
    ]
  );
}

#[test]
fn a_patch_that_spoils_the_scope_of_a_rule_is_the_line_reported() {
  let refuse_patch = |rule: &str, patch: &str| {
    let layers: Vec<DefinitionLayer> = [("base.ltx", rule), ("a_mod.ltx", patch)]
      .into_iter()
      .map(|(path, field)| DefinitionLayer {
        files: vec![source(path, field)],
      })
      .collect();
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    SoundDefinitions::read(&layers, &mut issues);
    assert!(issues.count_failures() > 0);

    issues.iter().map(ToString::to_string).collect::<Vec<_>>()
  };

  assert_eq!(
    refuse_patch(
      "[sound_rule.a]\nvolume = 1\nfiles = shot\n",
      "![sound_rule.a]\ndirectory = weapons\n"
    ),
    ["a_mod.ltx:2: failure: [sound_rule.a] directory: stands beside 'files': a rule has one of the two"]
  );
  assert_eq!(
    refuse_patch("[sound_rule.a]\ndirectory = weapons\n", "![sound_rule.a]\n!directory\n"),
    ["a_mod.ltx:2: failure: [sound_rule.a]: is for no sound: write its 'directory' or its 'files'"]
  );
}

#[test]
fn a_path_that_no_sound_has_is_refused_at_its_line() {
  assert_eq!(
    refuse(
      "[sound_rule.a]\ndirectory = weapons\\*\n\n\
       [sound_rule.b]\nfiles = weapons\\shot, weapons\\shot_?, c:\\shot\n"
    ),
    [
      "a.ltx:2: failure: [sound_rule.a] directory: the directory 'weapons\\*' has a *, which only a list of files takes",
      "a.ltx:5: failure: [sound_rule.b] files: the mask 'weapons\\shot_?' has a ?, which no sound has: only * stands \
       for others",
      "a.ltx:5: failure: [sound_rule.b] files: invalid X-Ray logical path: c:\\shot",
    ]
  );
}

#[test]
fn a_kind_that_is_no_sound_and_a_missing_preset_are_refused() {
  let issues: Vec<String> = refuse("[weapon.ak74]\ncost = 1\n");

  assert!(issues[0].contains("weapon"), "{issues:?}");

  let issues: Vec<String> = refuse(&format!(
    "{GUNSHOT}\n[sound_rule.ak74]\ndirectory = weapons\npreset = gunshto\n"
  ));

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].starts_with("a.ltx:7: failure: [sound_rule.ak74] preset: "),
    "{issues:?}"
  );
}

#[test]
fn the_file_beside_a_sound_takes_settings_and_a_preset_alone() {
  let definitions: SoundDefinitions = read_valid(&[GUNSHOT]);
  let read_sidecar = |text: &str| {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let settings: Option<SoundSettingsOverride> = definitions.read_sidecar(&source("shot.ltx", text), &mut issues);

    (settings, issues.iter().map(ToString::to_string).collect::<Vec<_>>())
  };

  assert_eq!(
    read_sidecar("preset = gunshot\nvolume = 0.8\n"),
    (
      Some(SoundSettingsOverride {
        preset: Some(String::from("gunshot")),
        volume: Some(0.8),
        ..SoundSettingsOverride::default()
      }),
      Vec::new()
    )
  );

  let (settings, issues) = read_sidecar("preset = cannon\n");

  assert_eq!(settings, None);
  assert!(issues[0].starts_with("shot.ltx:1: failure: preset: "), "{issues:?}");
  assert_eq!(read_sidecar("volume = -1\n").0, None);
  assert_eq!(read_sidecar("[sound_rule.a]\nvolume = 1\n").0, None);

  let (_, issues) = read_sidecar("directory = weapons\n");

  assert!(issues[0].starts_with("shot.ltx:1: warning: directory: "), "{issues:?}");
}

#[test]
fn what_is_written_reads_back_exactly() {
  // Neither has a short decimal form, and the first is lost when rounded to four decimals.
  let cannon: SoundSettings = SoundSettings {
    min_distance: 0.000_012_345_678,
    max_distance: 16_777_215.0,
    volume: 1.0 / 3.0,
    noise_distance: 0.0,
    is_occluded: false,
  };
  let masks: Vec<SoundMask> = [
    "weapons\\ak74\\shot_*",
    "weapons\\ak74\\draw, slow",
    "$no_sound",
    "голос\\крик [1]",
    "weapons\\ak74\\draw; slow",
    "weapons\\ak74\\hide; slow",
    " weapons\\ak74\\holster ",
  ]
  .into_iter()
  .map(|mask| SoundMask::new(mask).unwrap())
  .collect();
  let settings: SoundSettingsOverride = SoundSettingsOverride {
    volume: Some(0.1 + 0.2),
    ..SoundSettingsOverride::default()
  };
  let text: String = SoundDefinitionWriter::write(
    &BTreeMap::from([(String::from("cannon"), cannon)]),
    &[
      SoundRule {
        name: String::from("directory"),
        scope: SoundRuleScope::Directory(SoundDirectory::new("weapons\\big guns; old").unwrap()),
        settings: SoundSettingsOverride {
          preset: Some(String::from("cannon")),
          ..SoundSettingsOverride::default()
        },
      },
      SoundRule {
        name: String::from("files"),
        scope: SoundRuleScope::Files(masks.clone()),
        settings: settings.clone(),
      },
    ],
  );
  let definitions: SoundDefinitions = read_valid(&[&text]);

  assert_eq!(
    definitions.table.resolve("weapons\\big guns; old\\shot", None).unwrap(),
    cannon,
    "{text}"
  );

  for mask in &masks {
    let sound: String = mask.as_str().replace('*', "1");

    assert_eq!(
      Some(definitions.table.resolve(&sound, None).unwrap().volume),
      settings.volume,
      "{text}"
    );
  }

  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let sidecar: String = SoundDefinitionWriter::write_sidecar(&settings);

  assert_eq!(
    definitions.read_sidecar(&source("shot.ltx", &sidecar), &mut issues),
    Some(settings)
  );
}

#[test]
fn a_scope_that_is_malformed_is_reported_once() {
  for scope in [
    "directory =",
    "directory = { path = weapons }",
    "directory = weapons\nfiles.1 = weapons\\shot",
    "files = []",
    "files = \"\"",
    "files = weapons\\shot, , weapons\\draw",
  ] {
    let issues: Vec<String> = refuse(&format!("[sound_rule.a]\n{scope}\n"));

    assert_eq!(issues.len(), 1, "{scope}: {issues:?}");
  }
}
