use xrf_sound::VorbisFile;
use xrf_sound::fixtures::VorbisNoiseFixture;

/// Returns a version 3 X-Ray parameter block.
pub(crate) fn xray_comment(
  min_distance: f32,
  max_distance: f32,
  base_volume: f32,
  game_type: u32,
  max_ai: f32,
) -> Vec<u8> {
  [
    3u32.to_le_bytes(),
    min_distance.to_le_bytes(),
    max_distance.to_le_bytes(),
    base_volume.to_le_bytes(),
    game_type.to_le_bytes(),
    max_ai.to_le_bytes(),
  ]
  .concat()
}

/// Returns a sound whose comment header holds `comments`.
pub(crate) fn sound(comments: &[Vec<u8>]) -> Vec<u8> {
  VorbisFile::rewrite_comments(&VorbisNoiseFixture::sound(2, 12), |kept| *kept = comments.to_vec())
    .expect("a fixture sound is rewritten")
}
