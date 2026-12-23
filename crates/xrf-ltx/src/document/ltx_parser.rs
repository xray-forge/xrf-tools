use std::str::Chars;

use memchr::{memchr, memchr2};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;

use crate::document::{LtxCheck, LtxDocument, LtxItem, LtxItemKind, LtxKeyOperation, LtxSectionOperation, LtxSpan};
use crate::syntax::{
  LTX_SYMBOL_COMMENT, LTX_SYMBOL_INCLUDE, LTX_SYMBOL_INHERIT, LTX_SYMBOL_SECTION_CLOSE, LTX_SYMBOL_SECTION_OPEN,
  strip_engine_comment,
};

/// What one statement turned out to be, with its DLTX prefix removed.
enum StatementOperation<'a> {
  Include,
  Section(LtxSectionOperation, &'a str),
  Key(LtxKeyOperation, &'a str),
}

/// Ltx parser.
pub(crate) struct LtxParser<'a> {
  char: Option<char>,
  /// The input from `char` on, so a line is sliced rather than rebuilt a character at a time.
  at_char: &'a str,
  reader: Chars<'a>,
  line: usize,
  column: usize,
  /// Characters a sliced line moved the cursor past and the column has not counted yet: counted only when a position is
  /// asked for, since a line break resets the column first on nearly every line.
  uncounted: &'a str,
  /// Whitespace consumed since the last line break, kept only to rebuild an authored line verbatim.
  indent: String,
  is_preserving_source: bool,
  /// Whether only comments have been read, the block that may carry `@xrf-ltx` directives.
  is_metadata_header: bool,
  /// Whether a header has been read. `CInifile::Load` drops field lines before the first one, open quotes included.
  is_in_section: bool,
  /// Checks the leading comment block opted out of, in the order first named.
  skipped_checks: Vec<LtxCheck>,
  /// One authored line per statement, when preserving source.
  source_lines: Vec<Box<str>>,
}

impl Default for LtxParser<'_> {
  fn default() -> Self {
    Self {
      char: None,
      at_char: "",
      indent: String::new(),
      is_preserving_source: false,
      is_metadata_header: true,
      is_in_section: false,
      line: 0,
      column: 0,
      reader: "".chars(),
      uncounted: "",
      skipped_checks: Vec::new(),
      source_lines: Vec::new(),
    }
  }
}

impl<'a> LtxParser<'a> {
  /// The word an include statement opens with.
  const INCLUDE_DIRECTIVE: &'static str = "#include";

  /// Create new parser based on characters stream.
  pub(crate) fn new(reader: Chars<'a>) -> Self {
    let mut parser: Self = Self {
      reader,
      ..Self::default()
    };

    parser.bump();

    parser
  }

  /// A parser that also keeps each statement's line exactly as authored.
  ///
  /// For an editor that must write a file back with untouched lines byte-identical. Verification and formatting do not
  /// ask for it, so they do not pay the second copy of every line.
  pub(crate) fn new_preserving_source(reader: Chars<'a>) -> Self {
    let mut parser: Self = Self::new(reader);

    parser.is_preserving_source = true;

    parser
  }

  /// Parse the whole input into the document it was written as.
  ///
  /// The single scanning pass in this crate. Resolution, formatting, and include listing all read the result, so a
  /// command that verifies and reformats no longer scans twice.
  ///
  /// Every statement keeps its line, and each is exactly one line, so a gap between consecutive spans is a blank run.
  pub(crate) fn parse_document(&mut self) -> XrfResult<LtxDocument> {
    let mut items: Vec<LtxItem> = Vec::new();

    while let Some(item) = self.parse_next_item()? {
      items.push(LtxItem::from(item));
    }

    Ok(LtxDocument {
      items,
      skipped_checks: self.take_skipped_checks(),
      source_lines: std::mem::take(&mut self.source_lines),
    })
  }

  /// The next statement, its text borrowed from the input, or `None` at the end.
  ///
  /// For a reader that spends each statement as it comes rather than holding a document of them as
  /// [`Self::parse_document`] does.
  pub(crate) fn parse_next_item(&mut self) -> XrfResult<Option<LtxItem<&'a str>>> {
    self.skip_whitespaces();

    let Some(current_char) = self.char else {
      return Ok(None);
    };

    let span: LtxSpan = self.span_here();

    // Kept whole, comment included, because the document carries what a reformat needs to write back. The value of a
    // statement is unaffected: every `parse_*_from_line` splits the comment off itself.
    let line: &'a str = self.parse_until_eol();

    if self.is_preserving_source {
      self
        .source_lines
        .push(format!("{}{line}", self.indent).into_boxed_str());
    }

    let kind: LtxItemKind<&'a str> = if current_char == LTX_SYMBOL_COMMENT {
      // `;` is one byte, so the body starts at index 1.
      let text: &'a str = line[1..].trim();

      if self.is_metadata_header {
        // One column past the `;`, where the directive itself starts, which is what this diagnostic has always said.
        let position: LtxSpan = LtxSpan::new(span.line, span.column.saturating_add(1));

        self.parse_metadata_directive(text, position)?;
      }

      LtxItemKind::Comment { text }
    } else {
      self.is_metadata_header = false;

      match Self::split_statement_operation(line) {
        StatementOperation::Include => self
          .parse_include_from_line(line)
          .map_err(|error| Self::place_at(error, span))?,
        StatementOperation::Section(operation, rest) => {
          let header: LtxItemKind<&'a str> = self
            .parse_section_from_line(rest, operation)
            .map_err(|error| Self::place_at(error, span))?;

          self.is_in_section = true;

          header
        }
        StatementOperation::Key(operation, rest) => self.parse_key_value_from_line(rest, operation, span)?,
      }
    };

    Ok(Some(LtxItem::new(kind, span)))
  }

  /// The statement `line` holds where it stands inside a section, its first where a break parts it into several.
  pub(crate) fn parse_line_in_section(line: &'a str) -> XrfResult<Option<LtxItemKind<&'a str>>> {
    let mut parser: Self = Self::new(line.chars());

    parser.is_metadata_header = false;
    parser.is_in_section = true;

    Ok(parser.parse_next_item()?.map(|item| item.kind))
  }

  /// Takes the checks the leading comment block opted out of.
  pub(crate) fn take_skipped_checks(&mut self) -> Vec<LtxCheck> {
    std::mem::take(&mut self.skipped_checks)
  }

  /// Classify one statement and strip whatever DLTX prefix it carries.
  ///
  /// No config in any reference tree begins a line with `!`, `@`, `>` or `<`, so reading those as operations cannot
  /// change how a standard file parses. Whether an operation is *allowed* is the resolver's call, not this one's.
  fn split_statement_operation(line: &str) -> StatementOperation<'_> {
    // One look at the leading bytes, every marker being ASCII, in the order the operations are told apart: `!![` before
    // `![`, and a header before a key operation, so `![a]` overrides a section while `!a` deletes a key.
    const INCLUDE: u8 = LTX_SYMBOL_INCLUDE as u8;
    const OPEN: u8 = LTX_SYMBOL_SECTION_OPEN as u8;

    match line.as_bytes() {
      [INCLUDE, ..] => StatementOperation::Include,
      [b'!', b'!', OPEN, ..] => StatementOperation::Section(LtxSectionOperation::Delete, &line[2..]),
      [b'!', OPEN, ..] => StatementOperation::Section(LtxSectionOperation::Override, &line[1..]),
      [b'@', OPEN, ..] => StatementOperation::Section(LtxSectionOperation::SafeOverride, &line[1..]),
      [OPEN, ..] => StatementOperation::Section(LtxSectionOperation::Declare, line),
      [b'!', ..] => StatementOperation::Key(LtxKeyOperation::Delete, &line[1..]),
      [b'>', ..] => StatementOperation::Key(LtxKeyOperation::ListAppend, &line[1..]),
      [b'<', ..] => StatementOperation::Key(LtxKeyOperation::ListRemove, &line[1..]),
      _ => StatementOperation::Key(LtxKeyOperation::Set, line),
    }
  }

  fn parse_metadata_directive(&mut self, comment: &str, span: LtxSpan) -> XrfResult {
    let (line, column) = (span.get_line(), span.get_column());

    let mut parts: std::str::SplitWhitespace<'_> = comment.split_whitespace();

    if parts.next() != Some("@xrf-ltx") {
      return Ok(());
    }

    let Some(directive) = parts.next() else {
      return Err(XrfError::syntax(line, column, "Expected an @xrf-ltx directive name"));
    };

    if parts.next().is_some() {
      return Err(XrfError::syntax(
        line,
        column,
        "Expected exactly one @xrf-ltx directive",
      ));
    }

    let Some(check) = LtxCheck::from_skip_directive(directive) else {
      return Err(XrfError::syntax(
        line,
        column,
        format!("Unknown @xrf-ltx directive '{directive}'"),
      ));
    };

    if !self.skipped_checks.contains(&check) {
      self.skipped_checks.push(check);
    }

    Ok(())
  }
}

impl<'a> LtxParser<'a> {
  /// Where the cursor is, as a statement records it.
  ///
  /// `column` already counts from one and names the character now under the cursor, which is this statement's first.
  /// `line` counts from zero. `error` reports `column + 1` instead, meaning the position after what it consumed, and
  /// the metadata diagnostic keeps that older reading.
  fn span_here(&self) -> LtxSpan {
    LtxSpan::new(
      u32::try_from(self.line + 1).unwrap_or(u32::MAX),
      u32::try_from(self.get_column()).unwrap_or(u32::MAX),
    )
  }

  /// The column under the cursor, counting what a sliced line left uncounted.
  fn get_column(&self) -> usize {
    self.column + self.uncounted.chars().count()
  }

  fn bump(&mut self) {
    self.at_char = self.reader.as_str();
    self.char = self.reader.next();

    match self.char {
      Some('\n') => {
        self.line += 1;
        self.column = 0;
        self.uncounted = "";
      }
      Some(..) => {
        self.column += 1;
      }
      None => {}
    }
  }

  /// Places a syntax error at the statement it is of: the cursor stands past the line by the time it is judged.
  fn place_at(error: XrfError, span: LtxSpan) -> XrfError {
    match error {
      XrfError::Syntax { message, .. } => XrfError::syntax(span.get_line(), span.get_column(), message),
      error => error,
    }
  }

  /// Create parsing error.
  fn error<U, M: Into<String>>(&self, message: M) -> XrfResult<U> {
    Err(XrfError::syntax(self.line + 1, self.get_column() + 1, message))
  }

  /// Consume all the white space until the end of the line or a tab.
  fn skip_whitespaces(&mut self) {
    self.indent.clear();

    while let Some(char) = self.char {
      if !char.is_whitespace() && char != '\n' && char != '\t' && char != '\r' {
        break;
      }

      // The run after the last break is the indentation of the statement about to be read, which is the one part of an
      // authored line the statement text itself cannot carry.
      if self.is_preserving_source {
        if char == '\n' || char == '\r' {
          self.indent.clear();
        } else {
          self.indent.push(char);
        }
      }

      self.bump();
    }
  }

  /// The rest of the current line, leaving the cursor on the break that ends it.
  ///
  /// Sliced whole, the cursor still advancing one column per character, as stepping through it would.
  fn parse_until_eol(&mut self) -> &'a str {
    if matches!(self.char, None | Some('\n' | '\r')) {
      return "";
    }

    let text: &'a str = self.at_char;
    // Searched as bytes: both breaks are ASCII, which no byte of a wider character can be.
    let end: usize = memchr2(b'\n', b'\r', text.as_bytes()).unwrap_or(text.len());
    let line: &'a str = &text[..end];

    // The line's first character is the one under the cursor, already counted; the rest waits until a position is asked
    // for. A line that a lone `\r` ended leaves the last one standing, so it is counted before it is replaced.
    self.column += self.uncounted.chars().count();
    self.uncounted = &line[line.chars().next().map_or(0, char::len_utf8)..];
    self.reader = text[line.len()..].chars();
    self.bump();

    line
  }
}

impl LtxParser<'_> {
  /// Parse section name, inherited sections and comment from the line, under the operation its prefix asked for.
  fn parse_section_from_line<'line>(
    &self,
    line: &'line str,
    operation: LtxSectionOperation,
  ) -> XrfResult<LtxItemKind<&'line str>> {
    if line.is_empty() {
      return self.error("Failed to parse empty section statement");
    }

    let Some(section_ends_at) = line.find(LTX_SYMBOL_SECTION_CLOSE) else {
      return self.error("Failed to parse section statement without closing bracket ']'");
    };

    let section: &str = &line[1..section_ends_at];
    let after_header: &str = &line[section_ends_at + 1..];
    let remainder: &str = after_header.trim();

    let header = |parents: Box<[&'line str]>, comment: Option<&'line str>| LtxItemKind::Section {
      comment: comment.filter(|it| !it.is_empty()),
      name: section,
      operation,
      parents,
    };

    if remainder.is_empty() {
      Ok(header(Box::default(), None))
    } else if let Some(remainder) = after_header.strip_prefix(LTX_SYMBOL_INHERIT) {
      // Only straight after the bracket, as `CInifile::Load` looks for `]:`: `[child] : base` declares no parent.
      // Cut as a field's value is, at `;` or `//`, so a comment never reads as a parent's name.
      let inherited: &str = strip_engine_comment(remainder);
      let comment: Option<&str> = Self::strip_comment_marker(&remainder[inherited.len()..]);

      let parents: Box<[&str]> = inherited
        .split(',')
        .map(str::trim)
        .filter(|it| !it.is_empty())
        .collect();

      Ok(header(parents, comment))
    } else if remainder.starts_with(LTX_SYMBOL_INHERIT) {
      // `CInifile::Load` looks for `]:` only, so the engine would load `[child] : base` with no parent at all.
      self.error(format!(
        "Failed to parse section statement '{line}': parents follow ']' directly, as in '[{section}]:base'"
      ))
    } else {
      // Anything else after the brackets is no part of the header, and the engine reads past it: shipped configs write
      // column captions there (`[m_dog_step_params]   fwdleftleg ...`). Kept whole as the header's comment, so a
      // reformat writes it back behind a `;` rather than dropping any of it.
      Ok(header(
        Box::default(),
        Some(Self::strip_comment_marker(remainder).unwrap_or(remainder)),
      ))
    }
  }

  /// The text of a comment `rest` opens with `;` or `//`, trimmed; none where it opens with neither.
  fn strip_comment_marker(rest: &str) -> Option<&str> {
    rest
      .strip_prefix(LTX_SYMBOL_COMMENT)
      .or_else(|| rest.strip_prefix("//"))
      .map(str::trim)
  }

  /// Parse the file an include statement names, and its comment.
  ///
  /// The name is what sits between the first two quotes after the directive, which is how the engine's `CInifile` reads
  /// it, so `#include "file.ltx"`, `#include("file.ltx")` and any spacing around the quotes all name `file.ltx`.
  fn parse_include_from_line<'line>(&self, line: &'line str) -> XrfResult<LtxItemKind<&'line str>> {
    let (include, comment) = match line.trim().split_once(LTX_SYMBOL_COMMENT) {
      Some((include, comment)) => (include.trim(), Some(comment.trim())),
      None => (line.trim(), None),
    };

    let Some(name) = include
      .strip_prefix(Self::INCLUDE_DIRECTIVE)
      .and_then(|rest| rest.split('"').nth(1))
    else {
      return self.error(format!(
        "Expected correct '#include \"config.ltx\"' statement, got '{include}'"
      ));
    };

    if name.is_empty() {
      return self.error(String::from(
        "Expected valid file name in include statement, got empty file name",
      ));
    }

    if !XrayExtension::Ltx.matches(name) {
      return self.error(format!(
        "Included file should have .{} extension, got '{name}'",
        XrayExtension::Ltx
      ));
    }

    Ok(LtxItemKind::Include {
      comment: comment.filter(|it| !it.is_empty()),
      path: name,
    })
  }

  /// The key, value and comment of a field line starting at `span`, cut as [`strip_engine_comment`] cuts it.
  ///
  /// A value in a section with an odd number of quotes is refused: the engine reads the next lines into it, or warns
  /// and drops the quote at a `[...]` line, and this parser reads one line per statement.
  fn parse_key_value_from_line<'line>(
    &self,
    line: &'line str,
    operation: LtxKeyOperation,
    span: LtxSpan,
  ) -> XrfResult<LtxItemKind<&'line str>> {
    if line.is_empty() {
      return self.error("Failed to parse empty value statement");
    }

    let kept: &str = strip_engine_comment(line);
    let comment: Option<&str> = Self::strip_comment_marker(&line[kept.len()..]);
    let data: &str = kept.trim();

    // By byte rather than with `split_once`, whose search by character is slower to read every field with.
    let (key, value) = match memchr(b'=', data.as_bytes()) {
      None => (data, None),
      Some(equals) => (data[..equals].trim(), Some(data[equals + 1..].trim())),
    };

    // `CInifile::Load` drops a field with no name without a word, so the line is a mistake the config means to fix.
    if key.is_empty() && value.is_some() {
      return Err(XrfError::syntax(
        span.get_line(),
        span.get_column(),
        "Field has no name before '=', and the engine drops the line",
      ));
    }

    // The line is cut already, so its value's quotes are what the engine keeps.
    if self.is_in_section && value.is_some_and(|value| value.bytes().filter(|&byte| byte == b'"').count() % 2 == 1) {
      return Err(XrfError::syntax(
        span.get_line(),
        span.get_column(),
        format!(
          "Value of '{key}' leaves a quote open, and the engine reads the following lines into it, or warns and \
           drops the quote"
        ),
      ));
    }

    Ok(LtxItemKind::Key {
      comment: comment.filter(|it| !it.is_empty()),
      name: key,
      operation,
      value,
    })
  }
}

#[cfg(test)]
mod test {
  use crate::binding::LtxRecordReader;
  use crate::document::{LtxCheck, LtxItemKind, LtxKeyOperation, LtxParser, LtxSectionOperation, LtxSpan};
  use crate::ltx::Ltx;
  use crate::syntax::ROOT_SECTION;

  /// A plain header, as a line parses to.
  fn section<'a>(name: &'a str, parents: &[&'a str], comment: Option<&'a str>) -> LtxItemKind<&'a str> {
    LtxItemKind::Section {
      comment,
      name,
      operation: LtxSectionOperation::Declare,
      parents: Box::from(parents),
    }
  }

  /// A plain field, as a line parses to.
  fn field<'a>(name: &'a str, value: Option<&'a str>, comment: Option<&'a str>) -> LtxItemKind<&'a str> {
    LtxItemKind::Key {
      comment,
      name,
      operation: LtxKeyOperation::Set,
      value,
    }
  }

  /// An include, as a line parses to.
  fn include<'a>(path: &'a str, comment: Option<&'a str>) -> LtxItemKind<&'a str> {
    LtxItemKind::Include { comment, path }
  }

  #[test]
  fn parses_header_metadata_directive() {
    let ltx: Ltx = Ltx::read_from_str("; @xrf-ltx skip-inheritance\n[child]:missing\n").unwrap();

    assert!(ltx.is_check_skipped(LtxCheck::Inheritance));
    assert!(ltx.into_inherited().is_ok());
  }

  #[test]
  fn rejects_unknown_header_metadata_directive() {
    let error = Ltx::read_from_str("; @xrf-ltx skip-unknown\n[section]\n").unwrap_err();

    assert_eq!(
      error.to_string(),
      "Syntax error: 1:2 Unknown @xrf-ltx directive 'skip-unknown'"
    );
  }

  // A line is sliced whole, yet columns count characters and a lone `\r` ends a line without starting a new one.
  #[test]
  fn places_an_error_by_characters_after_wide_text_and_lone_returns() {
    for (input, expected_line, expected_column) in [
      ("ключ = 1\n[не", 2, 1),
      ("a = 1\r[не\r", 1, 7),
      ("a = 1\r\n\r\n  [не ; ж\nb = 2", 3, 3),
      ("a = 1\r\n\r\n  [не ; ж\rb = 2", 3, 3),
    ] {
      match Ltx::read_from_str(input).expect_err("an unclosed header") {
        xrf_error::XrfError::Syntax { line, col, .. } => {
          assert_eq!((line, col), (expected_line, expected_column), "{input:?}");
        }
        error => panic!("Unexpected error {error}"),
      }
    }
  }

  #[test]
  fn ignores_metadata_directive_after_ltx_content() {
    let ltx: Ltx = Ltx::read_from_str("[section]\n; @xrf-ltx skip-inheritance\n").unwrap();

    assert!(!ltx.is_check_skipped(LtxCheck::Inheritance));
  }

  #[test]
  fn test_read_section() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[section]", LtxSectionOperation::Declare)
        .unwrap(),
      section("section", &[], None)
    );
  }

  #[test]
  fn test_read_section_with_inherited() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[section]: a,   b, c", LtxSectionOperation::Declare)
        .unwrap(),
      section("section", &["a", "b", "c"], None)
    );
  }

  #[test]
  fn test_read_section_with_empty_inherited() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[section]:  ", LtxSectionOperation::Declare)
        .unwrap(),
      section("section", &[], None)
    );
  }

  #[test]
  fn test_read_section_with_empty_inherited_comment() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[section]:  ;;;; test", LtxSectionOperation::Declare)
        .unwrap(),
      section("section", &[], Some(";;; test"))
    );
  }

  #[test]
  fn test_read_section_with_inherited_comment() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line(
          "[section]: a,  b    ;   commented phrase ",
          LtxSectionOperation::Declare
        )
        .unwrap(),
      section("section", &["a", "b"], Some("commented phrase"))
    );
  }

  // The engine cuts a header at `//` as it cuts a value, so the comment names no parent.
  #[test]
  fn test_read_section_with_inherited_slash_comment() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[section]: a, b // the base sections", LtxSectionOperation::Declare)
        .unwrap(),
      section("section", &["a", "b"], Some("the base sections"))
    );
  }

  // `CInifile::Load` finds parents only at `]:`, so a header spacing them apart declares none, and the engine reads
  // past the rest as it does a caption.
  #[test]
  fn refuses_parents_apart_from_the_bracket() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[section]: a, b", LtxSectionOperation::Declare)
        .unwrap(),
      section("section", &["a", "b"], None)
    );
    assert!(
      parser
        .parse_section_from_line("[section] : a, b", LtxSectionOperation::Declare)
        .is_err()
    );
    assert!(Ltx::read_from_str("[base]\nx = 1\n[child] : base\n").is_err());
  }

  #[test]
  fn test_read_section_with_comment() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[section];commented phrase ", LtxSectionOperation::Declare)
        .unwrap(),
      section("section", &[], Some("commented phrase"))
    );
  }

  /// Shipped configs write column captions after a header, and a reformat has to keep every character of them:
  /// `[m_dog_step_params]   fwdleftleg` becomes a comment reading `fwdleftleg`, not `wdleftleg`.
  #[test]
  fn keeps_text_after_a_header_whole_as_its_comment() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line(
          "[m_dog_step_params]   fwdleftleg   fwdrightleg",
          LtxSectionOperation::Declare
        )
        .unwrap(),
      section("m_dog_step_params", &[], Some("fwdleftleg   fwdrightleg"))
    );
    assert_eq!(
      parser
        .parse_section_from_line("[logic]r", LtxSectionOperation::Declare)
        .unwrap(),
      section("logic", &[], Some("r"))
    );
  }

  /// A header followed by a character wider than a byte is read, never sliced inside that character.
  #[test]
  fn reads_a_header_followed_by_non_ascii_text() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_section_from_line("[marsh_20]Жовтий", LtxSectionOperation::Declare)
        .unwrap(),
      section("marsh_20", &[], Some("Жовтий"))
    );
  }

  #[test]
  fn names_the_file_between_the_first_two_quotes_of_an_include() {
    let parser: LtxParser<'_> = Default::default();

    for line in [
      "#include \"file.ltx\"",
      "#include(\"file.ltx\")",
      "#include   \"file.ltx\"",
      "#include\t\"file.ltx\" trailing",
    ] {
      assert_eq!(
        parser.parse_include_from_line(line).unwrap(),
        include("file.ltx", None),
        "for {line}"
      );
    }

    assert_eq!(
      parser.parse_include_from_line("#include \"file.ltx\" ; why").unwrap(),
      include("file.ltx", Some("why"))
    );
  }

  /// A malformed include is refused with an error, whatever characters follow the directive.
  #[test]
  fn refuses_an_unquoted_include_rather_than_aborting() {
    let parser: LtxParser<'_> = Default::default();

    assert!(parser.parse_include_from_line("#include ЖЖ.ltx").is_err());
    assert!(Ltx::read_from_str("#include ЖЖЖЖЖ.ltx\n").is_err());
  }

  #[test]
  fn test_read_key_value() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_key_value_from_line("  key   =   value", LtxKeyOperation::Set, LtxSpan::default())
        .unwrap(),
      field("key", Some("value"), None)
    );
  }

  #[test]
  fn test_read_key_value_comment() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_key_value_from_line(
          "  key   =   1     ;   some phrase",
          LtxKeyOperation::Set,
          LtxSpan::default()
        )
        .unwrap(),
      field("key", Some("1"), Some("some phrase"))
    );
  }

  #[test]
  fn refuses_a_value_whose_quote_stays_open_on_its_line() {
    for (input, expected) in [
      (
        "[box]\nx = \"open\n",
        "Syntax error: 2:1 Value of 'x' leaves a quote open, and the engine reads the following lines into it, or warns and drops the quote",
      ),
      (
        "[box]\n  x = \"a\" \"b\r\n",
        "Syntax error: 2:3 Value of 'x' leaves a quote open, and the engine reads the following lines into it, or warns and drops the quote",
      ),
      (
        "[box]\n>list = \"a\n",
        "Syntax error: 2:1 Value of 'list' leaves a quote open, and the engine reads the following lines into it, or warns and drops the quote",
      ),
    ] {
      assert_eq!(
        Ltx::read_from_str(input).expect_err("an open quote").to_string(),
        expected,
        "{input:?}"
      );
    }
  }

  #[test]
  fn counts_quotes_in_the_part_of_the_line_the_engine_keeps() {
    for refused in [
      // The pair spans the `;`, so the engine keeps the line whole and sees three quotes.
      "x = \"a ; b\" \"c",
      // The first pair closes before the `;`, so the engine cuts there and sees three quotes.
      "x = \"a\" \"b ; c\"",
      // Nothing closes the first quote, so the engine cuts at the `;`.
      "x = \"a;b",
      "x = \"a // b",
      // Only the first `/` can open a comment, so this line is kept whole.
      "x = \"a/b\" // \"c",
    ] {
      assert!(
        Ltx::read_from_str(&format!("[s]\n{refused}\n")).is_err(),
        "{refused:?} to be refused"
      );
    }

    for read in [
      "x = 1",
      "x = \"a;b\"",
      "$spawn = \" ; quest_items\\toolkit_1\"",
      "$spawn = \"monsters\\lurker\" ; \"monsters\\chimera\" ; option",
      "x = 1 ; say \"hi",
      "x = 1 // say \"hi",
      "bare \"word",
      "k\"ey = v",
      "x = a // b = \"c",
    ] {
      assert!(
        Ltx::read_from_str(&format!("[s]\n{read}\n")).is_ok(),
        "{read:?} to be read"
      );
    }
  }

  // The engine drops a field line before the first header whole, open quote included.
  #[test]
  fn reads_an_open_quote_before_the_first_section_as_one_line() {
    let ltx: Ltx = Ltx::read_from_str("root = \"open\n[s]\nx = 1\n").expect("a root field read as one line");

    assert_eq!(ltx.get_from(ROOT_SECTION, "root"), Some("\"open"));
    assert_eq!(ltx.get_from("s", "x"), Some("1"));
    assert!(Ltx::read_from_str("root = \"open\n[s]\nx = \"open\n").is_err());
  }

  #[test]
  fn refuses_custom_data_written_across_lines() {
    let input: &str = "[box]\r\ncustom_data = \"[logic]\r\ncfg = scripts\\\\box.ltx ; kept\r\n\r\n[story_object]\r\nstory_id = box\"\r\nname = box\r\n";

    assert_eq!(
      Ltx::read_from_str(input)
        .expect_err("custom data across lines")
        .to_string(),
      "Syntax error: 2:1 Value of 'custom_data' leaves a quote open, and the engine reads the following lines into it, or warns and drops the quote"
    );
  }

  #[test]
  fn refuses_an_open_quote_through_every_reader() {
    let input: &str = "[box]\nx = \"open\ny = 1\n";
    let expected: &str = "Syntax error: 2:1 Value of 'x' leaves a quote open, and the engine reads the following lines into it, or warns and drops the quote";

    for error in [
      Ltx::read_from_str(input).map(drop),
      Ltx::read_document_from_str(input).map(drop),
      Ltx::read_document_from_str_preserving_source(input).map(drop),
      Ltx::format_from_str(input).map(drop),
      LtxRecordReader::read_str(input, |_| Ok(())),
    ] {
      assert_eq!(error.expect_err("an open quote").to_string(), expected);
    }
  }

  #[test]
  fn test_read_key_only() {
    let parser: LtxParser<'_> = Default::default();

    assert_eq!(
      parser
        .parse_key_value_from_line("  key   ", LtxKeyOperation::Set, LtxSpan::default())
        .unwrap(),
      field("key", None, None)
    );
  }
}
