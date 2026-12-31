use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_config::ConfigFile;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_sound_xray_import::fixtures::SoundFixture;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::import::xray_definition_import::XrayDefinitionImport;

/// Imports a tree of `sounds`, by their paths in it, and a config.
fn import(name: &str, sounds: &[(&str, &[u8])]) -> XrfResult<XrayDefinitionImport> {
  let mut files: Vec<(&str, &[u8])> = vec![("configs/system.ltx", b"[bread]\nclass = S_FOOD\n")];

  files.extend(sounds);

  let root: PathBuf = GeneratedTree::fill(&format!("game/import-sounds-{name}"), &files)?;
  let project: LtxProject = LtxProject::open_at_roots_opt(
    &XrayRoots::one(root, XrayMountMode::Auto),
    Some("configs"),
    LtxProjectOptions::default(),
  )?;
  let system: ConfigFile = ConfigFile::of_resolution("system.ltx", project.system_ltx()?);

  XrayDefinitionImport::read_tree(&project, &system, None)
}

#[test]
fn writes_the_settings_of_the_sounds_as_rules_and_notes_what_they_lack() -> XrfResult {
  let near: Vec<u8> = SoundFixture::heard_up_to(20.0).render_ogg()?;
  let ambient: Vec<u8> = SoundFixture::heard_up_to(20.0).with_ambient_type().render_ogg()?;
  let bare: Vec<u8> = SoundFixture::render_ogg_without_comment();
  let import: XrayDefinitionImport = import(
    "settings",
    &[
      ("sounds/weapons/Shot.ogg", &near),
      ("sounds/weapons/wind.v2.ogg", &ambient),
      ("sounds/music/outro.ogg", &bare),
      ("sounds/music/broken.ogg", b"broken"),
    ],
  )?;
  let sounds: Vec<(&str, usize, String)> = import
    .files
    .iter()
    .filter(|file| file.path.starts_with("sounds/"))
    .map(|file| (file.path.as_str(), file.definitions, file.text.replace("\r\n", "\n")))
    .collect();
  let notes: Vec<String> = import
    .notes
    .iter()
    .map(ToString::to_string)
    .filter(|note| note.starts_with("[sounds"))
    .collect();

  assert_eq!(
    sounds,
    [(
      "sounds/weapons.ltx",
      2,
      String::from(
        "[sound_rule.weapons]\ndirectory = weapons\nmax_distance = 20\n\n\
         [sound_rule.weapons.wind_v2]\nfiles = weapons\\wind.v2\nis_occluded = false\n"
      )
    )]
  );
  assert_eq!(notes.len(), 3, "{notes:?}");
  assert!(notes[0].starts_with("[sounds\\music\\broken.ogg]: gives no settings: "));
  assert_eq!(
    notes[1],
    "[sounds\\music\\outro.ogg]: has no settings of its own, so it has the defaults"
  );
  assert_eq!(notes[2], "[sounds]: types for the AI are not kept: World ambient 1");

  Ok(())
}

#[test]
fn replaces_every_other_file_for_sounds_only_when_forced() -> XrfResult {
  let near: Vec<u8> = SoundFixture::heard_up_to(20.0).render_ogg()?;
  let written: PathBuf = GeneratedTree::fill(
    "game/import-sounds-old-rules",
    &[
      (
        "sounds/deep/hand.LTX",
        "[sound_rule.hand]\nfiles = weapons\\shot\nvolume = 0.5\n",
      ),
      ("sounds/notes.txt", "kept"),
    ],
  )?;
  let with_sounds: XrayDefinitionImport = import("old-rules-new", &[("sounds/weapons/shot.ogg", &near)])?;
  let without_sounds: XrayDefinitionImport = import("old-rules-none", &[])?;

  assert_eq!(without_sounds.write(&written, false)?, Vec::<String>::new());
  assert_eq!(without_sounds.list_other_files(&written)?, ["sounds/deep/hand.LTX"]);

  assert!(with_sounds.write(&written, false).is_err());
  assert!(!written.join("sounds/weapons.ltx").exists());

  assert_eq!(with_sounds.write(&written, true)?, ["sounds/deep/hand.LTX"]);
  assert!(written.join("sounds/weapons.ltx").is_file());
  assert!(written.join("sounds/notes.txt").is_file());
  assert_eq!(with_sounds.write(&written, true)?, Vec::<String>::new());

  Ok(())
}
