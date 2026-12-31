use std::path::{Path, PathBuf};

use serde_json::Value;
use xrf_archive_pack::{ArchivePackConfig, ArchivePackDirectory, ArchivePacker};
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_sound::fixtures::{VorbisNoiseFixture, WaveFixture};
use xrf_testing::GeneratedTree;

use crate::verify::VerifyCommand;

const DEFINITIONS: &str = "definitions/sounds/weapons.ltx";
const SHOT_WAVE: &str = "sounds/weapons/shot.wav";
const SHOT_OGG: &str = "sounds/weapons/Shot.ogg";
const RELOAD: &str = "sounds/weapons/reload.wav";

/// Finding of the check.
#[derive(Debug, PartialEq)]
struct Found {
  /// The rule and the subject.
  place: String,
  message: String,
}

fn create_tree(name: &str, files: &[(&str, &[u8])]) -> PathBuf {
  GeneratedTree::fill(&format!("sound-verify/{name}"), files).expect("the tree is written")
}

fn create_wave() -> Vec<u8> {
  WaveFixture::sound(8_000, 1, &[1; 100])
}

/// Checks `tree`, which lies over `roots`, and returns the report.
fn verify_with_report(tree: &Path, roots: &[&Path]) -> Value {
  let mut arguments: Vec<String> = vec![
    String::from("verify"),
    tree.display().to_string(),
    String::from("--json"),
  ];

  for root in roots {
    arguments.extend([String::from("--root"), root.display().to_string()]);
  }

  let (verdict, report) = run_command_with_result(&VerifyCommand, &arguments);
  let report: Value = report.expect("a report");
  let has_failure: bool = list_findings(&report).iter().any(|it| it["severity"] == "failure");

  assert_eq!(verdict.is_err(), has_failure, "{report}");

  report
}

fn list_findings(report: &Value) -> Vec<Value> {
  report["checks"][0]["findings"].as_array().cloned().unwrap_or_default()
}

fn verify_over(tree: &Path, roots: &[&Path]) -> Vec<Found> {
  let read = |finding: &Value, name: &str| String::from(finding[name].as_str().unwrap_or("-"));

  list_findings(&verify_with_report(tree, roots))
    .iter()
    .map(|it| Found {
      place: format!("{} {}", read(it, "ruleId"), read(it, "subject")),
      message: read(it, "message"),
    })
    .collect()
}

fn verify(tree: &Path) -> Vec<Found> {
  verify_over(tree, &[])
}

fn found(place: &str, message: &str) -> Found {
  Found {
    place: String::from(place),
    message: String::from(message),
  }
}

#[test]
fn a_tree_without_faults_passes() {
  let definitions: &[u8] = b"[sound.weapons.shot]
files = sounds\\weapons\\shot.ogg
layers.far.files = sounds\\weapons\\reload.wav

[sound_preset.quiet]
volume = 0.5

[sound_rule.weapons]
directory = weapons
preset = quiet

[sound_rule.reload]
files = weapons\\reload, weapons\\sh*
";
  let tree: PathBuf = create_tree(
    "clean",
    &[
      (DEFINITIONS, definitions),
      (SHOT_OGG, &VorbisNoiseFixture::sound(1, 20)),
      (RELOAD, &create_wave()),
      ("sounds/notes.txt", b"no sound"),
    ],
  );
  let report: Value = verify_with_report(&tree, &[]);

  assert_eq!(list_findings(&report), Vec::<Value>::new());
  assert_eq!(report["totalFiles"], 2);
  assert_eq!(report["totalSounds"], 1);
  assert_eq!(report["totalRules"], 2);
}

#[test]
fn a_file_that_does_not_decode_to_its_end_is_a_failure() {
  let wave: Vec<u8> = create_wave();
  let tree: PathBuf = create_tree(
    "unreadable",
    &[
      ("sounds/cut.wav", &wave[..wave.len() - 100]),
      ("sounds/text.ogg", b"no sound"),
      ("sounds/empty.wav", &WaveFixture::sound(8_000, 1, &[])),
      ("sounds/surround.wav", &WaveFixture::sound(8_000, 6, &[1; 600])),
      ("sounds/whole.wav", &wave),
    ],
  );
  let mod_tree: PathBuf = create_tree("unreadable_mod", &[("sounds/shot.wav", &wave)]);
  let places: Vec<String> = verify(&tree).into_iter().map(|it| it.place).collect();

  assert_eq!(
    places,
    [
      "sound.unreadable sounds/cut.wav",
      "sound.unreadable sounds/empty.wav",
      "sound.unreadable sounds/surround.wav",
      "sound.unreadable sounds/text.ogg"
    ]
  );
  assert_eq!(verify_over(&mod_tree, &[&tree]), []);
}

#[test]
fn a_second_file_for_one_sound_is_told_of_in_one_tree() {
  let ogg: Vec<u8> = VorbisNoiseFixture::sound(1, 20);
  let game: PathBuf = create_tree("duplicate", &[(SHOT_WAVE, &create_wave()), (SHOT_OGG, &ogg)]);
  let mod_tree: PathBuf = create_tree("duplicate_mod", &[(SHOT_OGG, &ogg)]);

  assert_eq!(
    verify(&game),
    [found(
      "sound.duplicate sounds/weapons/Shot.ogg",
      "sounds/weapons/shot.wav plays in its place where a sound is named without its extension"
    )]
  );
  assert_eq!(verify_over(&mod_tree, &[&game]), []);
}

#[test]
fn a_definition_names_files_that_are_there() {
  let definitions: &[u8] = b"[sound.weapons.shot]
files = sounds\\weapons\\shot.ogg
layers.far.files = [sounds\\weapons\\far.wav, sounds\\weapons\\reload.wav]
";
  let tree: PathBuf = create_tree("missing", &[(DEFINITIONS, definitions), (SHOT_WAVE, &create_wave())]);
  let game: PathBuf = create_tree(
    "missing_game",
    &[
      (SHOT_OGG, &VorbisNoiseFixture::sound(1, 20)),
      (RELOAD, &create_wave()),
      ("sounds/weapons/far.wav", &create_wave()),
    ],
  );

  assert_eq!(
    verify(&tree),
    [
      found(
        "sound.missing-file definitions/sounds/weapons.ltx:2",
        "[sound.weapons.shot] files: sounds\\weapons\\shot.ogg is not there, but sounds\\weapons\\shot.wav is"
      ),
      found(
        "sound.missing-file definitions/sounds/weapons.ltx:3",
        "[sound.weapons.shot] layers.far.files: sounds\\weapons\\far.wav is not there"
      ),
      found(
        "sound.missing-file definitions/sounds/weapons.ltx:3",
        "[sound.weapons.shot] layers.far.files: sounds\\weapons\\reload.wav is not there"
      ),
    ]
  );
  assert_eq!(verify_over(&tree, &[&game]), []);
}

#[test]
fn a_rule_that_fits_no_sound_is_told_of() {
  let definitions: &[u8] = b"[sound_rule.ak47]
directory = weapons\\ak47
volume = 2

[sound_rule.reload]
files = weapons\\shot, weapons\\reload, weapons\\relaod*
volume = 2
";
  let tree: PathBuf = create_tree("unused", &[(DEFINITIONS, definitions), (SHOT_WAVE, &create_wave())]);
  let game: PathBuf = create_tree(
    "unused_game",
    &[
      ("sounds/weapons/ak47/shot.wav", &create_wave()),
      (RELOAD, &create_wave()),
    ],
  );

  assert_eq!(
    verify(&tree),
    [
      found(
        "sound.unused-rule definitions/sounds/weapons.ltx:2",
        "[sound_rule.ak47] directory: no sound is in weapons\\ak47"
      ),
      found(
        "sound.unused-rule definitions/sounds/weapons.ltx:6",
        "[sound_rule.reload] files: no sound fits weapons\\relaod*"
      ),
      found(
        "sound.unused-rule definitions/sounds/weapons.ltx:6",
        "[sound_rule.reload] files: no sound fits weapons\\reload"
      ),
    ]
  );
  assert_eq!(
    verify_over(&tree, &[&game]),
    [found(
      "sound.unused-rule definitions/sounds/weapons.ltx:6",
      "[sound_rule.reload] files: no sound fits weapons\\relaod*"
    )]
  );
}

#[test]
fn a_tie_of_rules_is_told_of_once_for_all_its_sounds() {
  let rule = |name: &str, volume: &str| format!("[sound_rule.{name}]\ndirectory = weapons\nvolume = {volume}\n");
  let game: PathBuf = create_tree(
    "tie",
    &[
      (DEFINITIONS, rule("weapons", "2").as_bytes()),
      (SHOT_WAVE, &create_wave()),
      (RELOAD, &create_wave()),
    ],
  );
  let message = |loser: &str, winner: &str| {
    format!(
      "[sound_rule.{winner}] wins over [sound_rule.{loser}] by its name alone, as they fit 2 sound(s) equally well, \
       such as weapons\\reload"
    )
  };

  assert_eq!(verify(&game), []);

  // The mod's rule is the one to change, whether it wins or not.
  for (name, loser, winner) in [("zone", "zone", "weapons"), ("arms", "weapons", "arms")] {
    let mod_tree: PathBuf = create_tree(
      &format!("tie_{name}"),
      &[("definitions/sounds/mod.ltx", rule(name, "3").as_bytes())],
    );

    assert_eq!(
      verify_over(&mod_tree, &[&game]),
      [found(
        "sound.rule-tie definitions/sounds/mod.ltx:2",
        &message(loser, winner)
      )]
    );
  }
}

#[test]
fn definitions_with_errors_are_not_compared_with_the_sounds() {
  let refused: &[u8] = b"[sound_rule.none]\ndirectory = none\nvolume = loud\n";
  let tree: PathBuf = create_tree("refused", &[(DEFINITIONS, refused), (SHOT_WAVE, &create_wave())]);
  let mod_tree: PathBuf = create_tree("refused_mod", &[(RELOAD, &create_wave())]);
  let places: Vec<String> = verify(&tree).into_iter().map(|it| it.place).collect();

  assert_eq!(
    places,
    [
      "sound.unchecked-definitions -",
      "sound.definition definitions/sounds/weapons.ltx:3"
    ]
  );
  // The game has them without the mod too.
  assert_eq!(
    verify_over(&mod_tree, &[&tree]),
    [found(
      "sound.unchecked-definitions -",
      &format!(
        "no definition was compared with the sounds, as these files have errors: {}",
        xrf_fs::format_portable_path(tree.join(DEFINITIONS))
      )
    )]
  );
}

#[test]
fn a_mod_that_breaks_the_definitions_of_the_game_fails() {
  let game: PathBuf = create_tree(
    "broken_game",
    &[
      (
        "definitions/sounds/presets.ltx",
        b"[sound_preset.quiet]\nvolume = 0.5\n",
      ),
      (
        DEFINITIONS,
        b"[sound_rule.weapons]\ndirectory = weapons\npreset = quiet\n",
      ),
      (SHOT_WAVE, &create_wave()),
    ],
  );
  let weapons: String = xrf_fs::format_portable_path(game.join(DEFINITIONS));

  assert_eq!(verify(&game), []);

  for (name, file, text, line) in [
    // The later of two files by path is at fault, and here that is the game's.
    (
      "twice",
      "definitions/sounds/a_mod.ltx",
      "[sound_rule.weapons]\ndirectory = weapons\n",
      1,
    ),
    (
      "no_preset",
      "definitions/sounds/presets.ltx",
      "[sound_preset.loud]\nvolume = 2\n",
      3,
    ),
  ] {
    let mod_tree: PathBuf = create_tree(&format!("broken_{name}"), &[(file, text.as_bytes())]);
    let places: Vec<String> = verify_over(&mod_tree, &[&game])
      .into_iter()
      .map(|it| it.place)
      .collect();

    assert!(
      places.contains(&format!("sound.definition {weapons}:{line}")),
      "{name}: {places:?}"
    );
  }
}

#[test]
fn a_patch_answers_for_what_it_adds_alone() {
  let game: PathBuf = create_tree(
    "patched",
    &[
      (
        DEFINITIONS,
        b"[sound.shot]
files = [sounds\\weapons\\shot.wav, sounds\\weapons\\gone.wav]

[sound_rule.lost]
files = [weapons\\shot, weapons\\gone]
max_distance = 20

[sound_rule.near]
files = [weapons\\shot]
volume = 2
",
      ),
      (SHOT_WAVE, &create_wave()),
    ],
  );
  let patch: PathBuf = create_tree(
    "patch",
    &[(
      "definitions/sounds/mod.ltx",
      b"![sound.shot]
>files = sounds\\weapons\\new.wav

![sound_rule.lost]
>files = weapons\\new
volume = 3
",
    )],
  );

  assert_eq!(verify(&game).len(), 2);
  assert_eq!(
    verify_over(&patch, &[&game]),
    [
      found(
        "sound.missing-file definitions/sounds/mod.ltx:2",
        "[sound.shot] files: sounds\\weapons\\new.wav is not there"
      ),
      found(
        "sound.rule-tie definitions/sounds/mod.ltx:5",
        "[sound_rule.lost] wins over [sound_rule.near] by its name alone, as they fit 1 sound(s) equally well, such as \
         weapons\\shot"
      ),
      found(
        "sound.unused-rule definitions/sounds/mod.ltx:5",
        "[sound_rule.lost] files: no sound fits weapons\\new"
      ),
    ]
  );
}

#[test]
fn a_changed_preset_answers_for_the_tie_it_makes() {
  let game: PathBuf = create_tree(
    "preset_tie",
    &[
      (
        DEFINITIONS,
        b"[sound_preset.quiet]
volume = 0.5

[sound_rule.a]
directory = weapons
volume = 0.5

[sound_rule.b]
directory = weapons
preset = quiet
",
      ),
      (SHOT_WAVE, &create_wave()),
    ],
  );
  let patch: PathBuf = create_tree(
    "preset_tie_patch",
    &[("definitions/sounds/mod.ltx", b"![sound_preset.quiet]\nvolume = 0.7\n")],
  );
  let places: Vec<String> = verify_over(&patch, &[&game]).into_iter().map(|it| it.place).collect();

  assert_eq!(verify(&game), []);
  assert_eq!(places, ["sound.rule-tie definitions/sounds/mod.ltx:2"]);
}

#[test]
fn a_further_root_may_be_an_archive() {
  let game: PathBuf = create_tree("packed", &[(SHOT_WAVE, &create_wave())]);
  let volumes: PathBuf = create_tree("packed_volumes", &[("notes.txt", b"no volume")]);
  let mut config: ArchivePackConfig = ArchivePackConfig::new(&game, &volumes, "sounds");

  config.include_directories = vec![ArchivePackDirectory {
    path: String::from("sounds"),
    is_recursive: true,
  }];
  ArchivePacker::pack(&config).expect("the archive packs");

  let volume: PathBuf = xrf_fs::read_dir(&volumes)
    .expect("the directory reads")
    .map(|it| it.expect("an entry").path())
    .find(|it| !it.ends_with("notes.txt"))
    .expect("a volume");
  let mod_tree: PathBuf = create_tree(
    "packed_mod",
    &[(DEFINITIONS, b"[sound.shot]\nfiles = sounds\\weapons\\shot.wav\n")],
  );

  assert_eq!(verify(&mod_tree).len(), 1);
  assert_eq!(verify_over(&mod_tree, &[&volume]), []);
}

#[test]
fn a_further_root_that_does_not_open_is_refused() {
  let tree: PathBuf = create_tree("roots", &[(SHOT_WAVE, &create_wave())]);
  let archives: PathBuf = create_tree("roots_archives", &[("sounds.db0", b"no archive")]);

  for (root, expected) in [
    (tree.join("nowhere"), "No root to search at"),
    (archives.join("sounds.db0"), "does not open"),
  ] {
    let (verdict, _) = run_command_with_result(
      &VerifyCommand,
      &[
        "verify",
        &tree.display().to_string(),
        "--root",
        &root.display().to_string(),
      ]
      .map(String::from),
    );
    let error: String = verdict.expect_err("no such root").to_string();

    assert!(error.contains(expected), "{error}");
  }
}

#[test]
fn a_tree_without_sounds_is_refused() {
  let tree: PathBuf = create_tree("empty", &[("sounds/notes.txt", b"no sound")]);
  let (verdict, report) =
    run_command_with_result(&VerifyCommand, &[String::from("verify"), tree.display().to_string()]);

  assert_eq!(report, None);
  assert!(
    verdict
      .expect_err("nothing to check")
      .to_string()
      .contains("No sounds and no definitions of sounds in")
  );
}
