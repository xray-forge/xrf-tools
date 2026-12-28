use xrf_error::XrfResult;
use xrf_sound::VorbisFile;

use crate::parameters::xray_sound_comment_version::XraySoundCommentVersion;
use crate::parameters::xray_sound_game_type::XraySoundGameType;
use crate::parameters::xray_sound_parameters::XraySoundParameters;
use crate::sound_file::SoundFile;
use crate::sound_metadata::SoundMetadata;
use crate::tests::fixtures::{sound, xray_comment};

#[test]
fn reads_what_the_engine_loads_of_a_sound() -> XrfResult {
  let bytes: Vec<u8> = sound(&[xray_comment(2.0, 80.0, 0.5, 0x0800_0080, 40.0)]);
  let file: SoundFile = SoundFile::read_strictly_from_bytes(&bytes)?;

  assert_eq!(file.vorbis, VorbisFile::read_from_bytes(&bytes)?);
  assert_eq!(
    file.metadata,
    SoundMetadata::XRay {
      version: XraySoundCommentVersion::V3,
      parameters: XraySoundParameters {
        min_distance: 2.0,
        max_distance: 80.0,
        base_volume: 0.5,
        game_type: XraySoundGameType::WorldAmbient,
        max_ai_distance: 40.0,
      },
    }
  );

  Ok(())
}

#[test]
fn a_sound_without_a_block_the_engine_reads_plays_with_its_defaults() -> XrfResult {
  // Some re-encoded `ambient\blowout\blowout_boom_01` files carry the two bytes as their first comment.
  for comments in [
    Vec::new(),
    vec![b"TITLE=shot".to_vec()],
    vec![vec![0x03, 0x3d]],
    vec![Vec::new()],
  ] {
    let file: SoundFile = SoundFile::read_from_bytes(&sound(&comments))?;

    assert_eq!(file.metadata, SoundMetadata::EngineDefaults, "{comments:?}");
    assert_eq!(file.metadata.get_parameters(), XraySoundParameters::default());
  }

  Ok(())
}

#[test]
fn writes_parameters_in_place_of_the_block_or_ahead_of_another_first_comment() -> XrfResult {
  let title: Vec<u8> = b"TITLE=shot".to_vec();
  let parameters: XraySoundParameters = XraySoundParameters {
    min_distance: 3.0,
    max_distance: 120.0,
    base_volume: 0.8,
    game_type: XraySoundGameType::WeaponShooting,
    max_ai_distance: 90.0,
  };

  for comments in [
    vec![xray_comment(1.0, 50.0, 1.0, 0, 50.0), title.clone()],
    vec![title.clone()],
  ] {
    let file: SoundFile = SoundFile::read_from_bytes(&SoundFile::write_parameters(&sound(&comments), &parameters)?)?;

    assert_eq!(file.metadata.get_parameters(), parameters);
    assert_eq!(file.vorbis.comments, [parameters.write()?, title.clone()]);
  }

  Ok(())
}

#[test]
fn refuses_to_write_parameters_the_engine_does_not_load() {
  let parameters: XraySoundParameters = XraySoundParameters {
    max_distance: 0.0,
    ..XraySoundParameters::default()
  };

  assert!(SoundFile::write_parameters(&sound(&[]), &parameters).is_err());
}

#[test]
fn reads_the_parameters_from_the_start_of_a_sound() -> XrfResult {
  let whole: Vec<u8> = sound(&[xray_comment(2.0, 80.0, 0.5, 0x0800_0080, 40.0)]);

  assert!(whole.len() > SoundFile::PARAMETERS_HEAD_SIZE);
  assert_eq!(
    SoundFile::read_parameters_from_head(&whole[..SoundFile::PARAMETERS_HEAD_SIZE])?,
    SoundFile::read_from_bytes(&whole)?.metadata.get_parameters()
  );
  assert_eq!(
    SoundFile::read_parameters_from_head(&sound(&[]))?,
    XraySoundParameters::default(),
    "the engine's own for a sound carrying none"
  );
  assert!(SoundFile::read_parameters_from_head(b"no sound").is_err());

  Ok(())
}
