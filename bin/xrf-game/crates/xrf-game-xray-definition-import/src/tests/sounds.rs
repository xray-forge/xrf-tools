use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_config::ConfigFile;
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_sound_xray_import::fixtures::SoundFixture;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoots};

use crate::import::definition_import_directory::DefinitionImportDirectory;
use crate::import::xray_definition_import::XrayDefinitionImport;

/// Imports a tree of `sounds`, by their paths in it, and a config.
fn import(name: &str, sounds: &[(&str, &[u8])]) -> XrfResult<XrayDefinitionImport> {
  import_config(name, "[bread]\nclass = S_FOOD\n", sounds)
}

/// Imports a tree of `system` and `sounds`, by their paths in it.
fn import_config(name: &str, system: &str, sounds: &[(&str, &[u8])]) -> XrfResult<XrayDefinitionImport> {
  let mut files: Vec<(&str, &[u8])> = vec![("configs/system.ltx", system.as_bytes())];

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
      (
        "sounds/hand_made.ltx",
        "[sound.shot]\nfiles = sounds\\weapons\\shot.ogg\n",
      ),
    ],
  )?;
  let with_sounds: XrayDefinitionImport = import("old-rules-new", &[("sounds/weapons/shot.ogg", &near)])?;
  let without_sounds: XrayDefinitionImport = import("old-rules-none", &[])?;
  let directory: DefinitionImportDirectory<'_> = DefinitionImportDirectory::new(&written);

  assert_eq!(directory.write(&without_sounds, false)?, Vec::<String>::new());
  assert_eq!(
    directory.list_other_files(&without_sounds)?,
    ["sounds/deep/hand.LTX", "sounds/hand_made.ltx"]
  );

  assert!(directory.write(&with_sounds, false).is_err());
  assert!(!written.join("sounds/weapons.ltx").exists());

  let broken: PathBuf = written.join("sounds/broken.ltx");

  xrf_fs::write(&broken, "[[sound.step\n")?;

  assert!(
    directory
      .write(&with_sounds, true)
      .is_err_and(|error| error.to_string().contains("sounds/broken.ltx:1: failure: "))
  );
  assert!(written.join("sounds/deep/hand.LTX").is_file(), "nothing is changed");

  xrf_fs::remove_file(&broken)?;

  assert_eq!(directory.write(&with_sounds, true)?, ["sounds/deep/hand.LTX"]);
  assert!(written.join("sounds/weapons.ltx").is_file());
  assert!(written.join("sounds/notes.txt").is_file());
  assert!(
    written.join("sounds/hand_made.ltx").is_file(),
    "a definition that others may name stays"
  );
  assert_eq!(directory.write(&with_sounds, true)?, Vec::<String>::new());

  Ok(())
}

#[test]
fn defines_what_items_and_weapons_play_by_the_settings_of_the_recordings() -> XrfResult {
  let render = |min_distance: f32, base_volume: f32, max_ai_distance: f32| {
    let mut sound: SoundFixture = SoundFixture::heard_up_to(200.0);

    sound.parameters.min_distance = min_distance;
    sound.parameters.base_volume = base_volume;
    sound.parameters.max_ai_distance = max_ai_distance;
    sound.render_ogg()
  };
  let loud: Vec<u8> = render(5.0, 2.0, 150.0)?;
  let quiet: Vec<u8> = render(14.0, 0.5, 70.0)?;
  let import: XrayDefinitionImport = import_config(
    "definitions",
    "[water]\nclass = S_FOOD\nuse_sound = Weapons\\Shot_1\n\n\
     [bread]\nclass = S_FOOD\nuse_sound = weapons\\shot_1\n\n\
     [wpn_pm]\nclass = WP_PM\nsnd_shoot = pm_layers\nsnd_reload = weapons\\shot, 0.5\nsnd_draw = weapons\\lost\n\n\
     [pm_layers]\nsnd_1_layer = weapons\\shot\nsnd_1_layer1 = weapons\\shot_1\nsnd_1_layer2 = weapons\\shot_2\n\
     snd_2_layer = weapons\\_far\\shot_1, 2\nsnd_3_layer = weapons\\shot_2\n",
    &[
      ("sounds/weapons/shot.ogg", &loud),
      ("sounds/weapons/shot_1.ogg", &quiet),
      ("sounds/weapons/shot_2.ogg", &quiet),
      ("sounds/weapons/_far/shot_1.ogg", &loud),
    ],
  )?;
  let read = |path: &str| {
    import
      .files
      .iter()
      .find(|file| file.path == path)
      .map(|file| file.text.replace("\r\n", "\n"))
      .unwrap_or_default()
  };

  assert_eq!(
    read("sounds/named/weapons.ltx"),
    "\
[sound.weapons.lost]
files = sounds\\weapons\\lost.ogg

[sound.weapons.shot]
files = sounds\\weapons\\shot.ogg, sounds\\weapons\\shot_1.ogg, sounds\\weapons\\shot_2.ogg
min_distance = 5
max_distance = 200
volume = 2
layers.far = { files = [sounds\\weapons\\_far\\shot_1.ogg], min_distance = 5, max_distance = 200, volume = 4 }
layers.shot_2 = { files = [sounds\\weapons\\shot_2.ogg], min_distance = 14, max_distance = 200, volume = 0.5 }
noise_distance = 150

[sound.weapons.shot_1]
files = sounds\\weapons\\shot_1.ogg
min_distance = 14
max_distance = 200
volume = 0.5
noise_distance = 70

[sound.weapons.shot_2]
files = sounds\\weapons\\shot.ogg
min_distance = 5
max_distance = 200
noise_distance = 75
"
  );
  assert_eq!(
    read("items/consumables.ltx")
      .matches("sound = weapons.shot_1\n")
      .count(),
    2,
    "one sound for both"
  );
  assert!(
    read("weapons/firearms.ltx").ends_with("draw = weapons.lost\nshot = weapons.shot\nreload = weapons.shot_2\n"),
    "{}",
    read("weapons/firearms.ltx")
  );

  let notes: Vec<String> = import.notes.iter().map(ToString::to_string).collect();

  for note in [
    "[wpn_pm] snd_draw: plays 'weapons\\lost', which the tree does not have or cannot read",
    "[wpn_pm] snd_shoot: plays 'weapons\\shot_1' as the first of its layer, at volume 2 from 5 to 200 m; its own are 0.5 \
     and 14 to 200 m",
    "[wpn_pm] snd_shoot: plays 'weapons\\shot_2' as the first of its layer, at volume 2 from 5 to 200 m; its own are 0.5 \
     and 14 to 200 m",
  ] {
    assert!(notes.iter().any(|it| it == note), "{note}: {notes:#?}");
  }

  Ok(())
}

#[test]
fn walls_muffle_what_a_weapon_plays_and_pass_other_sounds_of_an_ambient_recording() -> XrfResult {
  let near: Vec<u8> = SoundFixture::heard_up_to(100.0).render_ogg()?;
  let distant: Vec<u8> = SoundFixture::heard_up_to(400.0).with_ambient_type().render_ogg()?;
  let other: Vec<u8> = SoundFixture::heard_up_to(100.0).with_ambient_type().render_ogg()?;
  let import: XrayDefinitionImport = import_config(
    "walls",
    "[wpn_pm]\nclass = WP_PM\nsnd_shoot = shot_layers\nsnd_draw = weapons\\far\\shot\n\n\
     [shot_layers]\nsnd_1_layer = weapons\\shot\nsnd_1_layer1 = weapons\\other\n\
     snd_2_layer = weapons\\far\\shot\n\n\
     [bread]\nclass = S_FOOD\nuse_sound = weapons\\far\\eat\n\n\
     [wpn_rocket]\nclass = G_RPG7\nsnd_fly_sound = weapons\\far\\fly\n",
    &[
      ("sounds/weapons/shot.ogg", &near),
      ("sounds/weapons/other.ogg", &other),
      ("sounds/weapons/far/shot.ogg", &distant),
      ("sounds/weapons/far/eat.ogg", &distant),
      ("sounds/weapons/far/fly.ogg", &distant),
    ],
  )?;
  let sounds: &str = &import
    .files
    .iter()
    .find(|file| file.path == "sounds/named/weapons.ltx")
    .expect("the sounds are written")
    .text
    .replace("\r\n", "\n");

  assert!(
    sounds.contains("layers.far = { files = [sounds\\weapons\\far\\shot.ogg], max_distance = 400 }\n"),
    "{sounds}"
  );

  for (name, is_occluded) in [("shot", true), ("eat", false), ("fly", false)] {
    let lines: &str = sounds
      .split(&format!("[sound.weapons.far.{name}]\n"))
      .nth(1)
      .and_then(|it| it.split("\n\n").next())
      .expect("the sound");

    assert_eq!(!lines.contains("is_occluded = false"), is_occluded, "{sounds}");
  }

  assert!(
    !import
      .notes
      .iter()
      .any(|note| note.message.contains("first of its layer")),
    "recordings that differ in their type alone play alike"
  );

  Ok(())
}

#[test]
fn a_name_with_a_dot_plays_the_recording_that_x_ray_finds_by_it() -> XrfResult {
  let near: Vec<u8> = SoundFixture::heard_up_to(20.0).render_ogg()?;
  let import: XrayDefinitionImport = import_config(
    "extensions",
    "[water]\nclass = S_FOOD\nuse_sound = items\\drink.ogg\n\n[bread]\nclass = S_FOOD\nuse_sound = items\\eat.v2\n",
    &[("sounds/items/drink.ogg", &near), ("sounds/items/eat.ogg", &near)],
  )?;
  let sounds: &str = &import
    .files
    .iter()
    .find(|file| file.path == "sounds/named/items.ltx")
    .expect("the sounds are written")
    .text
    .replace("\r\n", "\n");

  assert_eq!(
    sounds,
    "[sound.items.drink]\nfiles = sounds\\items\\drink.ogg\nmax_distance = 20\n\n\
     [sound.items.eat]\nfiles = sounds\\items\\eat.ogg\nmax_distance = 20\n"
  );

  Ok(())
}

#[test]
fn a_recording_that_the_tree_lacks_changes_neither_the_settings_nor_the_reach_of_the_others() -> XrfResult {
  let mut shot: SoundFixture = SoundFixture::heard_up_to(40.0);

  shot.parameters.max_ai_distance = 50.0;

  let import: XrayDefinitionImport = import_config(
    "lacking",
    "[wpn_pm]\nclass = WP_PM\nsnd_shoot = pm_layers\n\n\
     [pm_layers]\nsnd_1_layer = weapons\\lost\nsnd_1_layer1 = weapons\\gone\nsnd_1_layer2 = weapons\\shot\n\
     snd_2_layer = weapons\\far\\lost\n",
    &[("sounds/weapons/shot.ogg", &shot.render_ogg()?)],
  )?;
  let sounds: &str = &import
    .files
    .iter()
    .find(|file| file.path == "sounds/named/weapons.ltx")
    .expect("the sound is written")
    .text
    .replace("\r\n", "\n");

  assert!(sounds.contains("shot.ogg\nmax_distance = 40\n"), "{sounds}");
  assert!(sounds.ends_with("noise_distance = 50\n"), "{sounds}");

  Ok(())
}

#[test]
fn a_sound_that_a_wave_or_a_flac_plays_names_that_file() -> XrfResult {
  let near: Vec<u8> = SoundFixture::heard_up_to(20.0).render_ogg()?;
  let import: XrayDefinitionImport = import_config(
    "lossless",
    "[water]\nclass = S_FOOD\nuse_sound = items\\drink\n\n[bread]\nclass = S_FOOD\nuse_sound = items\\eat\n",
    &[
      ("sounds/items/drink.ogg", &near),
      ("sounds/items/drink.wav", b"not read"),
      ("sounds/items/Eat.flac", b"not read"),
    ],
  )?;
  let sounds: String = import
    .files
    .iter()
    .find(|file| file.path == "sounds/named/items.ltx")
    .expect("the sounds are written")
    .text
    .replace("\r\n", "\n");

  assert_eq!(
    sounds,
    "[sound.items.drink]\nfiles = sounds\\items\\drink.wav\nmax_distance = 20\n\n\
     [sound.items.eat]\nfiles = sounds\\items\\eat.flac\n"
  );
  assert!(
    !import
      .notes
      .iter()
      .any(|note| note.to_string().contains("does not have")),
    "{:?}",
    import.notes
  );

  Ok(())
}
