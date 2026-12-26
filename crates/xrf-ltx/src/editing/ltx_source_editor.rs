use std::path::Path;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{File, StagedFile};
use xrf_text::XrayEncoding;

use crate::document::{LtxItem, LtxItemKind, LtxParser, LtxSectionOperation};
use crate::editing::{LtxSourceLine, LtxSourceSection};
use crate::syntax::{LTX_LINE_SEPARATOR, find_value_change, fold_section_name, new_value_change_error};

/// Changes the text of one LTX file a field at a time, leaving every line it is not asked to change as it was written:
/// comments, order, alignment and line breaks with it.
///
/// It edits the sections the file declares itself, and knows nothing of what they inherit or of the files around it.
/// The file is parsed once, when opened; a change costs what its section holds, however long the file is.
#[derive(Clone, Debug)]
pub struct LtxSourceEditor {
  /// The whole file in order, the lines before the first header first, there or not.
  sections: Vec<LtxSourceSection>,
  /// Where each section the file declares lies, by folded name: the first of a name declared twice.
  positions: HashMap<String, usize>,
  /// The break a line added to the file ends with.
  line_break: &'static str,
}

impl LtxSourceEditor {
  /// Starts from `text`, the whole of a file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not parse, so nothing is written into one that is broken already.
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
      // A line is one statement, or blank and none, so the two are read in step.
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
          let name: Option<&str> = (operation == LtxSectionOperation::Declare).then_some(name);

          editor.push_section(LtxSourceSection::new(
            name,
            LtxSourceLine::new(line, None),
            !parents.is_empty(),
          ));
        }
        // A comment opened by `//` parses to a field with no name.
        Some(LtxItemKind::Key { name, .. }) if !name.is_empty() => {
          editor.push_line(LtxSourceLine::new(line, Some(name)));
        }
        _ => editor.push_line(LtxSourceLine::new(line, None)),
      }
    }

    Ok(editor)
  }

  /// Starts from the file at `path`, read in the Windows-1251 encoding every config is.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, or does not parse.
  pub fn read_from_path<P: AsRef<Path>>(path: P) -> XrfResult<Self> {
    Self::new(&XrayEncoding::WINDOWS_1251.read_to_string(&mut File::open(path.as_ref())?)?)
  }

  /// Writes the file as it stands to `path`, through a staged file and creating its directories, as
  /// [`crate::Ltx::write_to_path`] does.
  ///
  /// # Errors
  ///
  /// Returns an error when the text holds a character Windows-1251 has not, or the file cannot be written.
  pub fn write_to_path<P: AsRef<Path>>(&self, path: P) -> XrfResult {
    Ok(StagedFile::write_creating_directories(
      path.as_ref(),
      &XrayEncoding::WINDOWS_1251.encode_owned(self.get_text())?,
    )?)
  }

  /// The file as it stands.
  pub fn get_text(&self) -> String {
    let lines = || self.sections.iter().flat_map(LtxSourceSection::get_lines);
    let mut text: String = String::with_capacity(lines().map(|line| line.get_text().len()).sum());

    text.extend(lines().map(LtxSourceLine::get_text));

    text
  }

  /// Whether the file stands as `text`, told without building it.
  pub fn is_text(&self, text: &str) -> bool {
    self
      .sections
      .iter()
      .flat_map(LtxSourceSection::get_lines)
      .try_fold(text, |rest, line| rest.strip_prefix(line.get_text()))
      .is_some_and(str::is_empty)
  }

  /// Whether the file itself declares `section`.
  pub fn has_section(&self, section: &str) -> bool {
    self.positions.contains_key(&*fold_section_name(section))
  }

  /// Returns the sections the file declares, in order.
  pub fn list_sections(&self) -> impl Iterator<Item = &str> {
    self.sections.iter().filter_map(LtxSourceSection::get_name)
  }

  /// Returns the names of the fields `section` writes, in order. Empty when the file does not declare it.
  pub fn list_fields(&self, section: &str) -> impl Iterator<Item = &str> {
    self
      .positions
      .get(&*fold_section_name(section))
      .into_iter()
      .flat_map(|at| self.sections[*at].list_fields())
  }

  /// Whether the file declares `section` with parents, which may answer for a field taken out of it.
  pub fn is_inheriting(&self, section: &str) -> bool {
    self
      .positions
      .get(&*fold_section_name(section))
      .is_some_and(|at| self.sections[*at].is_inheriting())
  }

  /// Writes `value` as the field `key` of `section`: in its line where the section has one, else in a line of its own
  /// after the section's last field.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when the file declares no such section, or the line would not read back as
  /// `key` set to `value`.
  pub fn set(&mut self, section: &str, key: &str, value: &str) -> XrfResult {
    let line_break: &str = self.line_break;

    Self::set_field(self.require_section_mut(section)?, section, key, value, line_break)
  }

  /// Takes out the field `key` of `section`, every line of it where it is written twice; a section without one stays as
  /// it is, and one left without fields keeps its header and comments.
  ///
  /// # Errors
  ///
  /// Returns an error when the file declares no such section.
  pub fn remove(&mut self, section: &str, key: &str) -> XrfResult {
    self.require_section_mut(section)?.retain_fields(|name| name != key);

    Ok(())
  }

  /// Declares `section` holding `fields` at the end of the file, or makes those its only fields where the file declares
  /// it already: what they say is written into the lines there, and the lines of any other field go.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when a new header would not read back as `section`, or the line of any
  /// field as that field.
  pub fn set_section(&mut self, section: &str, fields: &[(String, String)]) -> XrfResult {
    let line_break: &str = self.line_break;
    let write = |mut target: LtxSourceSection| -> XrfResult<LtxSourceSection> {
      for (key, value) in fields {
        Self::set_field(&mut target, section, key, value, line_break)?;
      }

      Ok(target)
    };

    // Written aside and put in place whole, so a field refused leaves the file as it was.
    if let Some(held) = self.find_section_mut(section) {
      let mut kept: LtxSourceSection = held.clone();

      kept.retain_fields(|name| fields.iter().any(|(key, _)| key == name));
      *held = write(kept)?;
    } else {
      let added: LtxSourceSection = write(self.create_section(section)?)?;

      self.end_with_blank_line();
      self.push_section(added);
    }

    Ok(())
  }

  /// Adds an empty `section` after the section `beside`. Comments right above the next header stay with that header.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when the file already declares `section`, does not declare `beside`, or the
  /// name is not a valid header.
  pub fn add_section_after(&mut self, beside: &str, section: &str) -> XrfResult {
    if self.has_section(section) {
      return Err(XrfError::invalid(format!("The file declares [{section}] already")));
    }

    let at: usize = self.require_position(beside)?;
    let mut added: LtxSourceSection = self.create_section(section)?;
    let mut after: Vec<LtxSourceSection> = self.sections.split_off(at + 1);

    if !after.is_empty() {
      let comments: Vec<LtxSourceLine> = self.sections[at].take_next_comments();

      added.push(LtxSourceLine::new(self.line_break, None));

      for comment in comments {
        added.push(comment);
      }
    }

    self.end_with_blank_line();
    self.sections.push(added);
    self.sections.append(&mut after);
    self.index_sections();

    Ok(())
  }

  /// Removes the header of `section`, which has no fields. Its comments move to the section before it.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when the file does not declare `section` or it has a field.
  pub fn remove_empty_section(&mut self, section: &str) -> XrfResult {
    let at: usize = self.require_position(section)?;

    if let Some(key) = self.sections[at].list_fields().next() {
      return Err(XrfError::invalid(format!(
        "Section [{section}] holds the field '{key}', so its header stays"
      )));
    }

    let removed: LtxSourceSection = self.sections.remove(at);
    // The lines before the first header are a section too, so `at` is never 0.
    let before: &mut LtxSourceSection = &mut self.sections[at - 1];

    before.absorb(removed);

    if at == self.sections.len() {
      self.sections[at - 1].trim_end();
    }

    self.index_sections();

    Ok(())
  }

  /// Creates a section with only its header.
  fn create_section(&self, section: &str) -> XrfResult<LtxSourceSection> {
    LtxSourceLine::new_header(section, self.line_break)
      .map(|header| LtxSourceSection::new(Some(section), header, false))
      .ok_or_else(|| XrfError::invalid(format!("Section '{section}' would not read back by that name")))
  }

  /// Writes a field into `held`, the lines of `section`, saying what is wrong with one that would not read back.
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

  /// Ends the file with a blank line, for a section to follow.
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

  /// Appends `section`.
  fn push_section(&mut self, section: LtxSourceSection) {
    self.index_section(self.sections.len(), section.get_name());
    self.sections.push(section);
  }

  /// Rebuilds the index of sections after one moved.
  fn index_sections(&mut self) {
    let names: Vec<Option<String>> = self
      .sections
      .iter()
      .map(|section| section.get_name().map(String::from))
      .collect();

    self.positions.clear();

    for (at, name) in names.iter().enumerate() {
      self.index_section(at, name.as_deref());
    }
  }

  /// Records the position of the section `name`, unless an earlier one has that name.
  fn index_section(&mut self, at: usize, name: Option<&str>) {
    if let Some(name) = name {
      self.positions.entry(fold_section_name(name).into_owned()).or_insert(at);
    }
  }

  /// Adds `line` to the last section.
  fn push_line(&mut self, line: LtxSourceLine) {
    if let Some(section) = self.sections.last_mut() {
      section.push(line);
    }
  }

  fn require_section_mut(&mut self, section: &str) -> XrfResult<&mut LtxSourceSection> {
    let at: usize = self.require_position(section)?;

    Ok(&mut self.sections[at])
  }

  fn require_position(&self, section: &str) -> XrfResult<usize> {
    self
      .positions
      .get(&*fold_section_name(section))
      .copied()
      .ok_or_else(|| XrfError::not_found(format!("The file declares no section [{section}]")))
  }

  fn find_section_mut(&mut self, section: &str) -> Option<&mut LtxSourceSection> {
    self
      .sections
      .get_mut(*self.positions.get(&*fold_section_name(section))?)
  }
}
