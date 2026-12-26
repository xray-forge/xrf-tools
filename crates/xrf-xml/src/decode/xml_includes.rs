use xrf_error::{XrfError, XrfResult};
use xrf_text::XrayEncoding;

use crate::markup::XmlMarkup;

/// The engine's `#include "<name>"` lines, which splice other files into a document before it is parsed.
pub struct XmlIncludes;

impl XmlIncludes {
  /// Start of a line that another file replaces.
  const DIRECTIVE: &'static [u8] = b"#include";

  /// Deepest include nesting the engine accepts.
  const MAX_DEPTH: usize = 128;

  /// Longest include name the engine accepts, in bytes.
  const MAX_NAME_LENGTH: usize = 1024;

  /// Splices every `#include "<name>"` line into a document, as the engine's XML loader does before parsing.
  ///
  /// A line that opens with `#include` after blanks is replaced by the named file, expanded the same way; every other
  /// line is copied. Shipped character descriptions take their supplies and most of their dialogs this way.
  ///
  /// `read` maps an include name to its bytes. The engine opens names under `$game_config$`, so `gameplay\x.xml` is
  /// `configs\gameplay\x.xml` in a game tree. `encoding` is the one the document is read in, and decodes every include
  /// name, nested ones too: bytes are spliced as they are, and the included files' declarations are dropped.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a malformed directive, a name `encoding` cannot decode, or includes nested past 128
  /// levels, and passes on what `read` returns for a name it cannot open; the engine refuses each of these too.
  pub fn expand(
    source: &[u8],
    encoding: XrayEncoding,
    read: &mut dyn FnMut(&str) -> XrfResult<Vec<u8>>,
  ) -> XrfResult<Vec<u8>> {
    // Most documents have no include and are returned as written.
    if XmlMarkup::find(source, Self::DIRECTIVE).is_none() {
      return Ok(source.to_vec());
    }

    let mut expanded: Vec<u8> = Vec::with_capacity(source.len());

    Self::expand_into(source, encoding, read, 0, &mut expanded)?;

    Ok(expanded)
  }

  /// Returns the names a document's `#include` lines ask for, in order, decoded as `encoding`, without reading the
  /// files.
  ///
  /// Leaves out a malformed directive and a name `encoding` cannot decode, which [`Self::expand`] reports.
  pub fn list(source: &[u8], encoding: XrayEncoding) -> Vec<String> {
    if XmlMarkup::find(source, Self::DIRECTIVE).is_none() {
      return Vec::new();
    }

    source
      .split_inclusive(|byte| *byte == b'\n')
      .filter_map(|line| Self::parse_include(line.trim_ascii_end(), encoding).ok().flatten())
      .collect()
  }

  fn expand_into(
    source: &[u8],
    encoding: XrayEncoding,
    read: &mut dyn FnMut(&str) -> XrfResult<Vec<u8>>,
    depth: usize,
    expanded: &mut Vec<u8>,
  ) -> XrfResult {
    if depth >= Self::MAX_DEPTH {
      return Err(XrfError::invalid(format!(
        "XML includes nest deeper than {} levels",
        Self::MAX_DEPTH
      )));
    }

    for line in source.split_inclusive(|byte| *byte == b'\n') {
      let Some(name) = Self::parse_include(line.trim_ascii_end(), encoding)? else {
        expanded.extend_from_slice(line);

        continue;
      };

      Self::expand_into(Self::strip_prolog(&read(&name)?), encoding, read, depth + 1, expanded)?;

      // The engine writes a line break after every line it copies, the included file's last one too.
      if !expanded.ends_with(b"\n") {
        expanded.extend_from_slice(b"\r\n");
      }
    }

    Ok(())
  }

  /// Returns the name a line includes, decoded as `encoding`, or `None` for a line that is not an include.
  ///
  /// Follows `ParseInclude` in `xrCore/XML/XMLDocument.cpp`: blanks may precede the directive and the opening quote,
  /// and a name missing its closing quote runs to the end of the line.
  fn parse_include(line: &[u8], encoding: XrayEncoding) -> XrfResult<Option<String>> {
    let line: &[u8] = Self::trim_blanks(line);

    let Some(rest) = line.strip_prefix(Self::DIRECTIVE) else {
      return Ok(None);
    };

    let Some(quoted) = Self::trim_blanks(rest).strip_prefix(b"\"") else {
      return Err(XrfError::invalid(format!(
        "Invalid XML include directive '{}', the name must be quoted",
        String::from_utf8_lossy(line)
      )));
    };

    let name: &[u8] = quoted.split(|byte| *byte == b'"').next().unwrap_or_default();

    if name.is_empty() || name.len() > Self::MAX_NAME_LENGTH {
      return Err(XrfError::invalid(format!(
        "Invalid XML include directive '{}', the name must be 1 to {} bytes",
        String::from_utf8_lossy(line),
        Self::MAX_NAME_LENGTH
      )));
    }

    encoding.decode_field(name).map(Some).map_err(|_| {
      XrfError::invalid(format!(
        "Invalid XML include directive '{}', the name is not {}",
        String::from_utf8_lossy(line),
        encoding.name()
      ))
    })
  }

  /// Returns an included file's content without its byte order mark and XML declaration.
  ///
  /// The engine splices both mid-document, where its parser skips a declaration but a strict one refuses it. Shipped
  /// character parts do carry declarations.
  fn strip_prolog(content: &[u8]) -> &[u8] {
    let content: &[u8] = content.strip_prefix(XmlMarkup::UTF8_BYTE_ORDER_MARK).unwrap_or(content);
    let declaration: &[u8] = content.trim_ascii_start();

    if !declaration.starts_with(XmlMarkup::DECLARATION_START) {
      return content;
    }

    match XmlMarkup::find(declaration, XmlMarkup::INSTRUCTION_END) {
      Some(end) => &declaration[end + XmlMarkup::INSTRUCTION_END.len()..],
      None => content,
    }
  }

  /// Skips leading spaces and tabs, the blanks `std::isblank` matches.
  fn trim_blanks(bytes: &[u8]) -> &[u8] {
    let start: usize = bytes
      .iter()
      .position(|byte| *byte != b' ' && *byte != b'\t')
      .unwrap_or(bytes.len());

    &bytes[start..]
  }
}

#[cfg(test)]
mod tests;
