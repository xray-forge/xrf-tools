use std::path::PathBuf;

use xray_sound::{XraySoundGameType, XraySoundParameters};
use xray_thm::ThmSoundFile;
use xrf_error::XrfResult;
use xrf_sound::VorbisFile;
use xrf_sound_definition::SoundSettings;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

use crate::fixtures::SoundFixture;
use crate::{ImportedSound, XraySoundImport};

fn create_shot() -> SoundFixture {
  SoundFixture {
    parameters: XraySoundParameters {
      min_distance: 5.0,
      max_distance: 200.0,
      base_volume: 0.8,
      game_type: XraySoundGameType::WeaponShooting,
      max_ai_distance: 55.0,
    },
  }
}

#[test]
fn a_comment_and_a_thumbnail_give_the_same_settings() -> XrfResult {
  let imported: ImportedSound = ImportedSound {
    settings: SoundSettings {
      min_distance: 5.0,
      max_distance: 200.0,
      volume: 0.8,
      noise_distance: 55.0,
      is_occluded: true,
    },
    is_default: false,
    game_type: Some(String::from("Weapon shooting")),
    quality: None,
  };

  let ogg: Vec<u8> = create_shot().render_ogg()?;

  assert_eq!(XraySoundImport::read_ogg(&ogg)?, imported);
  assert_eq!(
    XraySoundImport::read_wave(Some(create_shot().render_thumbnail(0.5)?))?,
    ImportedSound {
      quality: Some(0.5),
      ..imported
    }
  );

  Ok(())
}

#[test]
fn a_sound_of_a_tree_holds_settings_only_in_an_ogg() -> XrfResult {
  let ogg: Vec<u8> = create_shot().render_ogg()?;
  // Longer than what is read of a sound at first.
  let long: Vec<u8> = VorbisFile::rewrite_comments(&ogg, |comments| comments.push(vec![b'x'; 20_000]))?;

  let root: PathBuf = GeneratedTree::fill(
    "xray_sound_import/own_settings",
    &[
      ("sounds/shot.ogg", ogg),
      ("sounds/long.ogg", long),
      ("sounds/step.wav", b"no sound".to_vec()),
      ("sounds/broken.ogg", b"no sound".to_vec()),
    ],
  )?;
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root)?;

  let search: XraySearch = XraySearch::new(vfs).with_search_path("root", XrayLookupScope::all());
  let read = |path: &str| XraySoundImport::read_settings(&search, &search.find(path)?.expect("the tree holds it"));

  assert_eq!(read("sounds\\shot.ogg")?.noise_distance, 55.0);
  assert_eq!(read("sounds\\long.ogg")?.noise_distance, 55.0);
  assert_eq!(read("sounds\\step.wav")?, SoundSettings::default());
  assert!(read("sounds\\broken.ogg").is_err());

  Ok(())
}

#[test]
fn only_an_ambient_sound_is_not_occluded() -> XrfResult {
  let ambient: ImportedSound = XraySoundImport::read_ogg(&SoundFixture::default().with_ambient_type().render_ogg()?)?;

  assert_eq!(
    ambient.settings,
    SoundSettings {
      is_occluded: false,
      ..SoundSettings::default()
    }
  );
  assert_eq!(ambient.game_type.as_deref(), Some("World ambient"));

  Ok(())
}

#[test]
fn a_sound_without_parameters_has_the_defaults() -> XrfResult {
  let expected: ImportedSound = ImportedSound {
    settings: SoundSettings::default(),
    is_default: true,
    game_type: None,
    quality: None,
  };

  assert_eq!(
    XraySoundImport::read_ogg(&SoundFixture::render_ogg_without_comment())?,
    expected
  );
  assert_eq!(XraySoundImport::read_wave(None)?, expected);

  Ok(())
}

#[test]
fn an_older_thumbnail_is_heard_by_creatures_as_far_as_by_the_player() -> XrfResult {
  let thumbnail: ThmSoundFile = ThmSoundFile {
    max_distance: 40.0,
    base_volume: None,
    max_ai_distance: None,
    ..ThmSoundFile::new_sound()
  };
  let settings: SoundSettings = XraySoundImport::read_wave(Some(thumbnail.write_to_bytes()?))?.settings;

  assert_eq!(settings.noise_distance, 40.0);
  assert_eq!(settings.volume, 1.0);

  Ok(())
}

#[test]
fn parameters_that_no_setting_can_have_are_refused() -> XrfResult {
  let mut quiet: SoundFixture = create_shot();
  let mut silent: SoundFixture = create_shot();

  quiet.parameters.base_volume = -1.0;
  silent.parameters.max_distance = 0.0;

  assert_eq!(
    XraySoundImport::read_ogg(&quiet.render_ogg()?).unwrap_err().to_string(),
    "Invalid error: The sound's base volume is -1, below zero"
  );
  assert!(XraySoundImport::read_wave(Some(silent.render_thumbnail(0.5)?)).is_err());

  Ok(())
}

#[test]
fn a_sound_has_the_name_of_its_path() -> XrfResult {
  assert_eq!(XraySoundImport::name_sound("Weapons/GP30.v2.OGG")?, "weapons\\gp30.v2");
  assert_eq!(XraySoundImport::name_sound("$no_sound.ogg")?, "$no_sound");

  for path in [
    "weapons\\shot_*.ogg",
    "shot?.ogg",
    "weapons\\.ogg",
    "..\\shot.ogg",
    "a \"shot\".ogg",
    "shot\n.ogg",
  ] {
    assert!(XraySoundImport::name_sound(path).is_err(), "{path}");
  }

  Ok(())
}
