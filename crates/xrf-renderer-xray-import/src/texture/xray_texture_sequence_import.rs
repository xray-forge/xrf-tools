use xrf_error::{XrfError, XrfResult};
use xrf_renderer_contract::RenderTextureSequence;

/// Imports a texture's `.seq` frame list, as `CTexture::Load` reads it: an optional `cycled` line, the frame rate, then
/// one texture a line.
pub struct XrayTextureSequenceImport;

impl XrayTextureSequenceImport {
  /// First line, in any case, that makes a sequence play back and forth.
  const CYCLED: &'static str = "cycled";

  /// Returns the frames of the list `text`, their names trimmed and blank lines skipped as the engine does.
  ///
  /// # Errors
  ///
  /// Returns an error for a frame rate that would make the engine divide by zero: missing, zero, negative or above
  /// 1000.
  pub fn import(text: &str) -> XrfResult<RenderTextureSequence> {
    let mut lines = text.lines();
    let mut rate: &str = lines.next().unwrap_or_default();
    let is_ping_pong: bool = rate.eq_ignore_ascii_case(Self::CYCLED);

    if is_ping_pong {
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

    Ok(RenderTextureSequence {
      // Whole milliseconds, as the engine divides them (`seqMSPF`).
      frame_ms: 1000 / fps,
      is_ping_pong,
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
