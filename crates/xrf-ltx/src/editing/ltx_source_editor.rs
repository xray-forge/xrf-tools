use std::path::Path;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, StagedFile};
use xrf_text::XrayEncoding;

use crate::document::{LtxItem, LtxItemKind, LtxParser, LtxSectionOperation};
use crate::editing::{LtxSourceLine, LtxSourceSection};
use crate::syntax::{LTX_LINE_SEPARATOR, find_value_change, fold_section_name, new_value_change_error};

/// Editor of one LTX file's text, a field at a time, that leaves every other line as written.
///
/// It edits only the sections the file declares, not what they inherit. The file is parsed once when opened, and a
/// change costs in proportion to its section.
#[derive(Clone, Debug)]
pub struct LtxSourceEditor {
  /// The whole file in order; the first entry holds the lines before the first header, possibly none.
  sections: Vec<LtxSourceSection>,
  /// Section positions by folded name; the first one for a name declared twice.
  positions: HashMap<String, usize>,
  /// Line break of a line added to the file.
  line_break: &'static str,
}

impl LtxSourceEditor {
  /// Opens the whole text of a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the text does not parse, so a broken file is never edited.
  pub fn new(text: &str) -> XrfResult<Self> {
    let mut parser: LtxParser<'_> = LtxParser::new(text.chars());
    let mut editor: Self = Self {
      sections: vec![LtxSourceSection::default()],
      positions: HashMap::default(),
      line_break: if text.contains('\n') && !text.contains(LTX_LINE_SEPARATOR) {
        "\n"
      } else {
        LTX_LINE_SEPARATOR
      },
    };

    for line in LtxSourceLine::split(text) {
      // Each line is one statement, or blank and none, so lines and statements are read in step.
      let item: Option<LtxItem<&str>> = if line.trim().is_empty() {
        None
      } else {
        parser.parse_next_item()?
      };

      match item.map(|item| item.kind) {
        Some(LtxItemKind::Section {
          name,
          operation,
          parents,
          ..
        }) => {
          let section: LtxSourceSection = LtxSourceSection::new(LtxSourceLine::new(line, None), !parents.is_empty());

          if operation == LtxSectionOperation::Declare {
            editor.declare_section(name, section);
          } else {
            editor.sections.push(section);
          }
        }
        // A `//` comment parses to a field with no name.
        Some(LtxItemKind::Key { name, .. }) if !name.is_empty() => {
          editor.push_line(LtxSourceLine::new(line, Some(name)));
        }
        _ => editor.push_line(LtxSourceLine::new(line, None)),
      }
    }

    Ok(editor)
  }

  /// Opens the file at `path`, read as Windows-1251.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or does not parse.
  pub fn read_from_path<P: AsRef<Path>>(path: P) -> XrfResult<Self> {
    Self::new(&XrayEncoding::WINDOWS_1251.read_to_string(&mut File::open(path.as_ref())?)?)
  }

  /// Writes the text to `path` through a staged file, creating its directories.
  ///
  /// # Errors
  ///
  /// Returns an error when the text has a character outside Windows-1251, or the file cannot be written.
  pub fn write_to_path<P: AsRef<Path>>(&self, path: P) -> XrfResult {
    Ok(StagedFile::write_creating_directories(
      path.as_ref(),
      &XrayEncoding::WINDOWS_1251.encode_owned(self.get_text())?,
    )?)
  }

  /// Returns the edited text.
  pub fn get_text(&self) -> String {
    let lines = || self.sections.iter().flat_map(LtxSourceSection::get_lines);
    let mut text: String = String::with_capacity(lines().map(|line| line.get_text().len()).sum());

    text.extend(lines().map(LtxSourceLine::get_text));

    text
  }

  /// Returns whether the edited text equals `text`, compared without building it.
  pub fn is_text(&self, text: &str) -> bool {
    self
      .sections
      .iter()
      .flat_map(LtxSourceSection::get_lines)
      .try_fold(text, |rest, line| rest.strip_prefix(line.get_text()))
      .is_some_and(str::is_empty)
  }

  /// Returns whether the file itself declares `section`.
  pub fn has_section(&self, section: &str) -> bool {
    self.positions.contains_key(&*fold_section_name(section))
  }

  /// Returns whether the file declares `section` with parents, from which a removed field may still inherit a value.
  pub fn is_inheriting(&self, section: &str) -> bool {
    self
      .positions
      .get(&*fold_section_name(section))
      .is_some_and(|at| self.sections[*at].is_inheriting())
  }

  /// Sets the field `key` of `section`, in its line where there is one, else in a new line after the section's last
  /// field.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when the file declares no such section, or the line would not read back as
  /// `key` set to `value`.
  pub fn set(&mut self, section: &str, key: &str, value: &str) -> XrfResult {
    let line_break: &str = self.line_break;

    Self::set_field(self.require_section_mut(section)?, section, key, value, line_break)
  }

  /// Removes every line of the field `key` from `section`, keeping the section's header and comments.
  ///
  /// # Errors
  ///
  /// Returns an error when the file declares no such section.
  pub fn remove(&mut self, section: &str, key: &str) -> XrfResult {
    self.require_section_mut(section)?.retain_fields(|name| name != key);

    Ok(())
  }

  /// Makes `fields` the only fields of `section`, declaring it at the end of the file when missing.
  ///
  /// In a declared section, existing lines take the new values and the lines of other fields are removed.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when a new header or the line of any field would not read back as given.
  pub fn set_section(&mut self, section: &str, fields: &[(String, String)]) -> XrfResult {
    let line_break: &str = self.line_break;
    let write = |mut target: LtxSourceSection| -> XrfResult<LtxSourceSection> {
      for (key, value) in fields {
        Self::set_field(&mut target, section, key, value, line_break)?;
      }

      Ok(target)
    };

    // Edited in a copy, so a refused field leaves the file unchanged.
    if let Some(held) = self.find_section_mut(section) {
      let mut kept: LtxSourceSection = held.clone();

      kept.retain_fields(|name| fields.iter().any(|(key, _)| key == name));
      *held = write(kept)?;
    } else {
      let header: LtxSourceLine = LtxSourceLine::new_header(section, line_break)
        .ok_or_else(|| XrfError::invalid(format!("Section '{section}' would not read back by that name")))?;
      let added: LtxSourceSection = write(LtxSourceSection::new(header, false))?;

      self.end_with_blank_line();
      self.declare_section(section, added);
    }

    Ok(())
  }

  /// Sets a field in `held`, the lines of `section`, or returns an error when it would not read back.
  fn set_field(held: &mut LtxSourceSection, section: &str, key: &str, value: &str, line_break: &str) -> XrfResult {
    held
      .set(key, value, line_break)
      .ok_or_else(|| match find_value_change(value, true) {
        Some(change) => new_value_change_error(section, key, change),
        None => XrfError::invalid(format!(
          "Field '{key}' of section '{section}' would not read back as set to '{value}'"
        )),
      })
  }

  /// Ends the file with a blank line, before a new section.
  fn end_with_blank_line(&mut self) {
    let line_break: &str = self.line_break;

    if let Some(ending) = self.sections.last_mut()
      && let Some(last) = ending.get_last_line_mut()
    {
      last.end_with(line_break);

      if !last.is_blank() {
        ending.push(LtxSourceLine::new(line_break, None));
      }
    }
  }

  /// Appends `section`, declared as `name`.
  fn declare_section(&mut self, name: &str, section: LtxSourceSection) {
    self
      .positions
      .entry(fold_section_name(name).into_owned())
      .or_insert(self.sections.len());
    self.sections.push(section);
  }

  /// Adds `line` to the last section.
  fn push_line(&mut self, line: LtxSourceLine) {
    if let Some(section) = self.sections.last_mut() {
      section.push(line);
    }
  }

  fn require_section_mut(&mut self, section: &str) -> XrfResult<&mut LtxSourceSection> {
    self
      .find_section_mut(section)
      .ok_or_else(|| XrfError::not_found(format!("The file declares no section [{section}]")))
  }

  fn find_section_mut(&mut self, section: &str) -> Option<&mut LtxSourceSection> {
    self
      .sections
      .get_mut(*self.positions.get(&*fold_section_name(section))?)
  }
}
