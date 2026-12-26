use xrf_error::{XrfError, XrfResult};

use crate::scene::texture::sequence::texture_sequence_timing::TextureSequenceTiming;

/// Frame list of a texture's `.seq` file as `CTexture::Load` reads it: an optional `cycled` line, the frame rate, then
/// one texture a line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TextureSequence {
  pub timing: TextureSequenceTiming,
  /// Texture references as written, in display order; a frame may repeat or carry an image extension.
  pub frames: Vec<String>,
}

impl TextureSequence {
  /// First line, in any case, that makes a sequence play back and forth.
  const CYCLED: &'static str = "cycled";

  /// Parses a frame list, trimming lines and skipping blank ones as the engine does.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame rate that would make the engine divide by zero: missing, zero, negative or above
  /// 1000.
  pub(crate) fn parse(text: &str) -> XrfResult<Self> {
    let mut lines = text.lines();
    let mut rate: &str = lines.next().unwrap_or_default();
    let is_cycled: bool = rate.eq_ignore_ascii_case(Self::CYCLED);

    if is_cycled {
      rate = lines.next().unwrap_or_default();
    }

    let fps: u32 = Self::parse_rate(rate)
      .filter(|fps| (1..=1000).contains(fps))
      .ok_or_else(|| {
        XrfError::invalid(format!(
          "A texture sequence's frame rate '{}' is not one from 1 to 1000",
          rate.trim()
        ))
      })?;

    Ok(Self {
      timing: TextureSequenceTiming {
        frame_ms: 1000 / fps,
        is_cycled,
      },
      frames: lines
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect(),
    })
  }

  /// Parses the number at the start of a line as `atoi` does, skipping leading blanks and stopping at the first other
  /// character. `None` for no number or a negative one.
  fn parse_rate(line: &str) -> Option<u32> {
    let digits: &str = line.trim_start().strip_prefix('+').unwrap_or(line.trim_start());
    let end: usize = digits.find(|it: char| !it.is_ascii_digit()).unwrap_or(digits.len());

    digits[..end].parse().ok()
  }
}
