use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_error::XrfResult;
use xrf_sound_xray_import::fixtures::SoundFixture;
use xrf_testing::GeneratedResources;

use crate::import_xray::ImportXrayCommand;

/// Creates a tree with `files` by their paths in it, and returns its root and a place to import to.
fn create_tree(name: &str, files: &[(&str, &[u8])]) -> XrfResult<(PathBuf, PathBuf)> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("sound-import-xray/{name}"))?;
  let tree: PathBuf = root.join("tree");

  for (path, bytes) in files {
    let file: PathBuf = tree.join(path);

    xrf_fs::create_dir_all(file.parent().unwrap())?;
    xrf_fs::write(file, bytes)?;
  }

  Ok((tree, root.join("written")))
}

fn import(input: &Path, destination: &Path, extra: &[&str]) -> (CommandResult, Option<Value>) {
  let mut arguments: Vec<String> = vec![
    String::from("import-xray"),
    input.display().to_string(),
    String::from("--dest"),
    destination.display().to_string(),
    String::from("--json"),
  ];

  arguments.extend(extra.iter().map(|it| String::from(*it)));

  run_command_with_result(&ImportXrayCommand, &arguments)
}

fn get_error(verdict: CommandResult) -> String {
  match verdict {
    Ok(()) => panic!("Expect the import to fail"),
    Err(error) => error.to_string(),
  }
}

#[test]
fn copies_every_sound_and_writes_its_settings_as_rules() -> XrfResult {
  let wind: Vec<u8> = SoundFixture::heard_up_to(20.0).with_ambient_type().render_ogg()?;
  let plain: Vec<u8> = SoundFixture::render_ogg_without_comment();
  let thumbnail: Vec<u8> = SoundFixture::heard_up_to(50.0).render_thumbnail(0.5)?;
  let (tree, written) = create_tree(
    "tree",
    &[
      ("sounds/Ambient/Wind_1.ogg", &wind),
      ("sounds/music/outro.ogg", &plain),
      ("sounds/weapons/shot.wav", b"a source is not decoded"),
      ("sounds/weapons/Shot.THM", &thumbnail),
      ("sounds/notes.txt", b"no sound"),
    ],
  )?;
  let (verdict, report) = import(&tree, &written, &[]);

  assert!(verdict.is_ok());
  assert_eq!(
    report,
    Some(json!({
      "checked": 3,
      "imported": 3,
      "presets": 0,
      "rules": 2,
      "definitions": ["definitions/sounds/ambient.ltx", "definitions/sounds/weapons.ltx"],
      "removed": [],
      "leftovers": [],
      "defaults": ["music\\outro"],
      "gameTypes": { "World ambient": ["ambient\\wind_1"] },
      "qualities": { "weapons\\shot": 0.5 },
      "findings": [],
    }))
  );
  assert_eq!(xrf_fs::read(written.join("sounds/ambient/wind_1.ogg"))?, wind);
  assert_eq!(xrf_fs::read(written.join("sounds/music/outro.ogg"))?, plain);
  assert_eq!(
    xrf_fs::read(written.join("sounds/weapons/shot.wav"))?,
    b"a source is not decoded"
  );
  assert!(!written.join("sounds/weapons/shot.thm").exists());
  assert_eq!(
    xrf_fs::read_to_string(written.join("definitions/sounds/ambient.ltx"))?,
    "[sound_rule.ambient]\r\ndirectory = ambient\r\nmax_distance = 20\r\nis_occluded = false\r\n"
  );

  Ok(())
}

#[test]
fn replaces_an_earlier_import_only_when_forced_and_removes_rules_that_no_sound_needs() -> XrfResult {
  let (tree, written) = create_tree(
    "again",
    &[(
      "sounds/weapons/shot.ogg",
      &SoundFixture::heard_up_to(50.0).render_ogg()?,
    )],
  )?;
  let rules: PathBuf = written.join("definitions/sounds/weapons.ltx");

  assert!(import(&tree.join("sounds"), &written, &[]).0.is_ok());
  assert!(rules.is_file());
  assert!(get_error(import(&tree, &written, &[]).0).contains("force it to replace them"));

  xrf_fs::write(
    tree.join("sounds/weapons/shot.ogg"),
    SoundFixture::render_ogg_without_comment(),
  )?;

  let (verdict, report) = import(&tree, &written, &["--force"]);

  assert!(verdict.is_ok());
  assert_eq!(report.unwrap()["removed"], json!(["definitions/sounds/weapons.ltx"]));
  assert!(!rules.exists());

  Ok(())
}

#[test]
fn rules_already_at_the_destination_are_in_the_way_and_replaced_when_forced() -> XrfResult {
  let (tree, written) = create_tree(
    "other-rules",
    &[(
      "sounds/weapons/shot.ogg",
      &SoundFixture::heard_up_to(50.0).render_ogg()?,
    )],
  )?;
  let rules: PathBuf = written.join("definitions/sounds/mods/quiet.ltx");

  xrf_fs::create_dir_all(rules.parent().unwrap())?;
  xrf_fs::write(&rules, "[sound_rule.quiet]\nfiles = weapons\\*\nvolume = 0.1\n")?;

  let sounds: PathBuf = written.join("definitions/sounds/mods/shot.ltx");

  xrf_fs::write(&sounds, "[sound.shot]\nfiles = sounds\\weapons\\shot.ogg\n")?;

  assert!(get_error(import(&tree, &written, &[]).0).contains("quiet.ltx"));
  assert!(!written.join("sounds").exists());

  let (verdict, report) = import(&tree, &written, &["--force"]);

  assert!(verdict.is_ok());
  assert_eq!(report.unwrap()["removed"], json!(["definitions/sounds/mods/quiet.ltx"]));
  assert!(!rules.exists());
  assert!(sounds.is_file(), "it gives no sound its settings by path");

  Ok(())
}

#[test]
fn a_file_of_sounds_where_the_rules_go_is_replaced_only_when_forced() -> XrfResult {
  let (tree, written) = create_tree(
    "sounds-in-the-way",
    &[(
      "sounds/weapons/shot.ogg",
      &SoundFixture::heard_up_to(50.0).render_ogg()?,
    )],
  )?;
  let sounds: PathBuf = written.join("definitions/sounds/weapons.ltx");

  xrf_fs::create_dir_all(sounds.parent().unwrap())?;
  xrf_fs::write(&sounds, "[sound.shot]\nfiles = sounds\\weapons\\shot.ogg\n")?;

  assert!(get_error(import(&tree, &written, &[]).0).contains("weapons.ltx"));
  assert!(xrf_fs::read_to_string(&sounds)?.starts_with("[sound.shot]"));
  assert_eq!(
    xrf_fs::read_dir(written.join("sounds/weapons"))?.count(),
    0,
    "nothing staged is left"
  );

  assert!(import(&tree, &written, &["--force"]).0.is_ok());
  assert!(xrf_fs::read_to_string(&sounds)?.starts_with("[sound_rule.weapons]"));

  Ok(())
}

#[test]
fn nothing_is_written_beside_a_file_that_does_not_read() -> XrfResult {
  let (tree, written) = create_tree(
    "broken-definitions",
    &[(
      "sounds/weapons/shot.ogg",
      &SoundFixture::heard_up_to(50.0).render_ogg()?,
    )],
  )?;
  let broken: PathBuf = written.join("definitions/sounds/hand.ltx");

  xrf_fs::create_dir_all(broken.parent().unwrap())?;
  xrf_fs::write(&broken, "[[sound.shot\n")?;

  assert!(get_error(import(&tree, &written, &["--force"]).0).contains("definitions/sounds/hand.ltx:1: failure: "));
  assert!(broken.is_file());
  assert_eq!(
    xrf_fs::read_dir(written.join("sounds/weapons"))?.count(),
    0,
    "nothing staged is left"
  );

  Ok(())
}

#[test]
fn finds_the_sounds_by_a_path_that_goes_up_to_them() -> XrfResult {
  let shot: Vec<u8> = SoundFixture::heard_up_to(50.0).render_ogg()?;
  let (tree, destination) = create_tree("up", &[("sounds/weapons/shot.ogg", &shot)])?;

  assert!(import(&tree.join("sounds/weapons/.."), &destination, &[]).0.is_ok());
  assert!(destination.join("sounds/weapons/shot.ogg").is_file());

  Ok(())
}

#[test]
fn writes_the_rules_alone_into_the_tree_that_has_the_sounds() -> XrfResult {
  let shot: Vec<u8> = SoundFixture::heard_up_to(50.0).render_ogg()?;
  let (tree, _) = create_tree("definitions-only", &[("sounds/weapons/Shot.ogg", &shot)])?;
  let (verdict, report) = import(&tree, &tree, &["--definitions-only"]);
  let report: Value = report.unwrap();

  assert!(verdict.is_ok());
  assert_eq!(report["definitions"], json!(["definitions/sounds/weapons.ltx"]));
  assert_eq!(report["leftovers"], json!([]));
  assert!(tree.join("definitions/sounds/weapons.ltx").is_file());
  assert_eq!(xrf_fs::read_dir(tree.join("sounds/weapons"))?.count(), 1);

  // The rules are in the way of the next import, and the sounds are not.
  assert!(import(&tree, &tree, &["--definitions-only"]).0.is_err());
  assert!(import(&tree, &tree, &["--definitions-only", "--force"]).0.is_ok());
  assert_eq!(xrf_fs::read(tree.join("sounds/weapons/Shot.ogg"))?, shot);

  Ok(())
}

#[test]
fn names_the_sounds_that_rules_written_alone_are_not_made_for() -> XrfResult {
  let shot: Vec<u8> = SoundFixture::heard_up_to(50.0).render_ogg()?;
  let (tree, written) = create_tree(
    "definitions-only-leftovers",
    &[
      ("sounds/weapons/shot.ogg", &shot),
      ("sounds/weapons/broken.ogg", b"broken"),
    ],
  )?;

  xrf_fs::create_dir_all(written.join("sounds/weapons"))?;
  xrf_fs::write(written.join("sounds/weapons/other.ogg"), &shot)?;

  let list_leftovers =
    |destination: &Path| import(&tree, destination, &["--definitions-only"]).1.unwrap()["leftovers"].clone();

  assert_eq!(list_leftovers(&written), json!(["sounds/weapons/other.ogg"]));
  assert_eq!(list_leftovers(&tree), json!(["sounds/weapons/broken.ogg"]));

  Ok(())
}

#[test]
fn a_copy_whose_name_has_other_capitals_than_latin_ones_is_of_the_import() -> XrfResult {
  let shot: Vec<u8> = SoundFixture::heard_up_to(50.0).render_ogg()?;
  let (tree, written) = create_tree("capitals", &[("sounds/Озвучка/Привет.ogg", &shot)])?;
  let (verdict, report) = import(&tree, &written, &[]);

  assert!(verdict.is_ok());
  assert_eq!(report.unwrap()["leftovers"], json!([]));

  Ok(())
}

#[test]
fn names_the_sounds_at_the_destination_that_it_does_not_write() -> XrfResult {
  let shot: Vec<u8> = SoundFixture::heard_up_to(50.0).render_ogg()?;
  let (tree, written) = create_tree(
    "leftovers",
    &[("sounds/a/shot.ogg", &shot), ("sounds/a/step.ogg", &shot)],
  )?;

  assert!(import(&tree, &written, &[]).0.is_ok());

  xrf_fs::write(tree.join("sounds/a/shot.ogg"), b"no sound")?;

  let (verdict, report) = import(&tree, &written, &["--force"]);

  assert!(verdict.is_err());
  assert_eq!(report.unwrap()["leftovers"], json!(["sounds/a/shot.ogg"]));

  Ok(())
}

#[test]
fn an_import_of_nothing_leaves_the_rules_of_an_earlier_one() -> XrfResult {
  let (tree, written) = create_tree(
    "nothing",
    &[("sounds/a/shot.ogg", &SoundFixture::heard_up_to(50.0).render_ogg()?)],
  )?;

  assert!(import(&tree, &written, &[]).0.is_ok());

  xrf_fs::write(tree.join("sounds/a/shot.ogg"), b"no sound")?;

  assert!(import(&tree, &written, &["--force"]).0.is_err());
  assert!(written.join("definitions/sounds/a.ltx").is_file());

  Ok(())
}

#[test]
fn reports_what_it_cannot_import_and_writes_the_rest() -> XrfResult {
  let shot: Vec<u8> = SoundFixture::heard_up_to(50.0).render_ogg()?;
  let (tree, written) = create_tree(
    "broken",
    &[
      ("sounds/weapons/broken.ogg", b"no sound"),
      ("sounds/weapons/shot.ogg", &shot),
      ("sounds/weapons/shot.wav", b"a second source"),
    ],
  )?;
  let (verdict, report) = import(&tree, &written, &[]);
  let report: Value = report.unwrap();
  let findings: Vec<&str> = report["findings"]
    .as_array()
    .unwrap()
    .iter()
    .map(|it| it["source"].as_str().unwrap().rsplit('/').next().unwrap())
    .collect();

  assert_eq!(
    get_error(verdict),
    "Error: Invalid error: The import met 2 error(s), and imported 1 of 2 sound(s)"
  );
  assert_eq!(findings, ["shot.wav", "broken.ogg"]);
  assert!(written.join("sounds/weapons/shot.ogg").is_file());
  assert!(!written.join("sounds/weapons/shot.wav").exists());
  assert!(!written.join("sounds/weapons/broken.ogg").exists());

  Ok(())
}

#[test]
fn takes_no_part_of_a_tree() -> XrfResult {
  let (tree, written) = create_tree(
    "part",
    &[("sounds/weapons/shot.ogg", &SoundFixture::render_ogg_without_comment())],
  )?;

  assert!(get_error(import(&tree.join("sounds/weapons"), &written, &[]).0).contains("has no 'sounds' directory"));
  assert!(!written.exists());

  Ok(())
}
