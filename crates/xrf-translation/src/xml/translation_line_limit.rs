use crate::xml::translation_overlong_line::TranslationOverlongLine;

/// Longest line of a string table the engine's XML reader takes.
///
/// The reader copies each line into a fixed buffer to expand `#include`s, and a longer line is fatal. One engine's
/// `XMLDocument` (`ParseFile`, `IReader::try_r_string`) takes up to 4095 bytes, while the extended engine's
/// `xrXMLParser` (`IReader::r_string`) takes 4094. The limit is the stricter one.
pub(crate) struct TranslationLineLimit;

impl TranslationLineLimit {
  /// Maximum bytes of a line, without its line break.
  pub(crate) const MAX_BYTES: usize = 4094;

  /// Finds every line of encoded `bytes` longer than [`Self::MAX_BYTES`].
  ///
  /// A line ends at a line feed or a carriage return, as in the engine's reader, but is numbered by line feeds, as in
  /// an editor.
  pub(crate) fn find_overlong(bytes: &[u8]) -> Vec<TranslationOverlongLine<'_>> {
    bytes
      .split(|byte| *byte == b'\n')
      .enumerate()
      .filter_map(|(index, line)| {
        line
          .split(|byte| *byte == b'\r')
          .max_by_key(|segment| segment.len())
          .filter(|segment| segment.len() > Self::MAX_BYTES)
          .map(|segment| TranslationOverlongLine {
            number: index + 1,
            bytes: segment,
          })
      })
      .collect()
  }

  /// Describes an overlong line for an error message.
  pub(crate) fn describe(number: usize, length: usize) -> String {
    format!(
      "line {number} is {length} bytes, past the {} the game's XML reader takes before refusing the file",
      Self::MAX_BYTES
    )
  }
}
