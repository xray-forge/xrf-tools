use std::time::Duration;

use xrf_error::XrfResult;

use crate::SoundHeader;
use crate::fixtures::{FlacFixture, VorbisNoiseFixture, WaveFixture};
use crate::tests::fixtures;

#[test]
fn a_wave_and_an_ogg_of_one_length_have_the_same_header() -> XrfResult {
  let ogg: SoundHeader = SoundHeader::read_from_bytes(&VorbisNoiseFixture::sound(2, 3))?;
  let samples: Vec<i16> = vec![0; usize::try_from(ogg.samples_count).expect("a short sound") * 2];
  let wave: SoundHeader = SoundHeader::read_from_bytes(&WaveFixture::sound(ogg.sample_rate, 2, &samples))?;

  assert_eq!(ogg.channels, 2);
  assert_eq!(wave, ogg);

  Ok(())
}

#[test]
fn a_header_gives_the_length_in_time() -> XrfResult {
  let header: SoundHeader = SoundHeader::read_from_bytes(&WaveFixture::sound(8_000, 1, &[0; 12_000]))?;

  assert_eq!(header.get_duration(), Duration::from_millis(1_500));

  let header: SoundHeader = SoundHeader::read_from_bytes(&fixtures::sound(&[]))?;

  assert_eq!(header.get_duration(), Duration::from_nanos(68_027_210));

  Ok(())
}

#[test]
fn a_strict_read_refuses_audio_that_does_not_decode_to_its_end() -> XrfResult {
  let samples: Vec<i16> = (0..20_000).map(|it| (it * 7) as i16).collect();
  let wave: Vec<u8> = WaveFixture::sound(48_000, 2, &samples);
  let flac: Vec<u8> = FlacFixture::sound(48_000, 2, &samples);

  for bytes in [VorbisNoiseFixture::sound(2, 40), wave.clone(), flac.clone()] {
    assert_eq!(
      SoundHeader::read_strictly_from_bytes(&bytes)?,
      SoundHeader::read_from_bytes(&bytes)?
    );
  }

  for (name, bytes) in [
    ("ogg", VorbisNoiseFixture::refused(2, 40)),
    ("wave", wave[..wave.len() / 2].to_vec()),
    ("flac", flac[..flac.len() / 2].to_vec()),
  ] {
    assert!(SoundHeader::read_from_bytes(&bytes).is_ok(), "{name}");
    assert!(SoundHeader::read_strictly_from_bytes(&bytes).is_err(), "{name}");
  }

  Ok(())
}

#[test]
fn bytes_of_no_sound_have_no_header() {
  assert!(SoundHeader::read_from_bytes(b"no sound").is_err());
  assert!(SoundHeader::read_from_bytes(b"OggS and no more").is_err());
  assert!(SoundHeader::read_from_bytes(b"").is_err());
}
