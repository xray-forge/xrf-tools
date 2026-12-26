use std::path::Path;

use xrf_collections::{HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, read_file};

use crate::ini_field::IniField;
use crate::ini_format::IniFormat;
use crate::ini_override::IniOverride;
use crate::ini_repeated_key::IniRepeatedKey;
use crate::ini_section::IniSection;

/// INI file: its sections and fields, in the order they were read or added.
///
/// Methods without an `_as` suffix use [`IniFormat::PLAIN`]; the `_as` methods take a format, such as
/// [`IniFormat::XRAY_SAVE_AS`] for a file the engine or the SDK saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IniFile {
  /// Added to only through [`Self::push_section`], and only for a name the file does not hold yet.
  pub(crate) sections: Vec<IniSection>,
  /// Section positions by name.
  pub(crate) positions: HashMap<String, usize>,
  pub(crate) overridden: Vec<IniOverride>,
}

impl IniFile {
  pub fn get_sections(&self) -> &[IniSection] {
    &self.sections
  }

  /// Returns the values a read dropped for a later line of the same key.
  pub fn get_overridden(&self) -> &[IniOverride] {
    &self.overridden
  }

  pub fn get_section(&self, name: &str) -> Option<&IniSection> {
    self.sections.get(*self.positions.get(name)?)
  }

  /// Returns a section the file must hold.
  ///
  /// # Errors
  ///
  /// Returns an error naming the section when it is missing.
  pub fn get_section_required(&self, name: &str) -> XrfResult<&IniSection> {
    self
      .get_section(name)
      .ok_or_else(|| XrfError::invalid(format!("File has no section [{name}]")))
  }

  /// Returns the section of that name, adding it after the others when missing.
  pub fn section_mut(&mut self, name: &str) -> &mut IniSection {
    let index: usize = match self.positions.get(name) {
      Some(index) => *index,
      None => self.push_section(IniSection::new(name)),
    };

    &mut self.sections[index]
  }

  /// Replaces the section of the same name and returns the old one, or adds `section` after the others.
  pub fn insert_section(&mut self, section: IniSection) -> Option<IniSection> {
    match self.positions.get(&section.name) {
      Some(index) => Some(std::mem::replace(&mut self.sections[*index], section)),
      None => {
        self.push_section(section);

        None
      }
    }
  }

  /// Adds a section after the others and returns its position; its name must be new to the file.
  fn push_section(&mut self, section: IniSection) -> usize {
    let index: usize = self.sections.len();

    self.positions.insert(section.name.clone(), index);
    self.sections.push(section);

    index
  }

  pub fn get(&self, section: &str, key: &str) -> Option<&str> {
    self.get_section(section)?.get(key)
  }

  /// Reads a plain file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not a plain INI file.
  pub fn read_from_path<P: AsRef<Path>>(path: &P) -> XrfResult<Self> {
    Self::read_from_path_as(path, &IniFormat::PLAIN)
  }

  /// Reads a file in `format`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is not valid in `format`.
  pub fn read_from_path_as<P: AsRef<Path>>(path: &P, format: &IniFormat) -> XrfResult<Self> {
    let bytes: Vec<u8> = read_file(path, "INI file was not read")?;

    Self::read_from_bytes_as(&bytes, format)
  }

  /// Reads a plain file's bytes.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a plain INI file.
  pub fn read_from_bytes(bytes: &[u8]) -> XrfResult<Self> {
    Self::read_from_bytes_as(bytes, &IniFormat::PLAIN)
  }

  /// Decodes and reads a file's bytes in `format`.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are invalid in the format's encoding, or for what [`Self::read_from_str_as`]
  /// refuses.
  pub fn read_from_bytes_as(bytes: &[u8], format: &IniFormat) -> XrfResult<Self> {
    Self::read_from_str_as(&format.encoding.decode(bytes)?, format)
  }

  /// Reads a plain file's text.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::read_from_str_as`] refuses.
  pub fn read_from_str(text: &str) -> XrfResult<Self> {
    Self::read_from_str_as(text, &IniFormat::PLAIN)
  }

  /// Reads `[name]` headers and `key = value` fields, skipping blank and `;` lines; no `=` means an empty value.
  ///
  /// Keys and values are trimmed. In a multi-line format, a value with an open double quote takes the next lines,
  /// joined by the format's line end. A repeated key is refused, or keeps its last value in the first one's place, as
  /// [`IniFormat::repeated_key`] says.
  ///
  /// # Errors
  ///
  /// Returns an error naming the line for a field before any section, a field with no key, a header without `]` or
  /// followed by anything but a `;` comment (LTX parents included), a refused repeated key, a repeated section, or an
  /// unclosed quote.
  pub fn read_from_str_as(text: &str, format: &IniFormat) -> XrfResult<Self> {
    let mut file: Self = Self::default();
    let mut lines = text
      .split('\n')
      .map(|line| line.strip_suffix('\r').unwrap_or(line))
      .enumerate();

    while let Some((index, line)) = lines.next() {
      let number: usize = index + 1;
      let content: &str = line.trim();

      if content.is_empty() || content.starts_with(';') {
        continue;
      }

      if let Some(header) = content.strip_prefix('[') {
        let (name, rest) = header
          .split_once(']')
          .ok_or_else(|| Self::line_error(number, "the section header has no ']'"))?;
        let rest: &str = rest.trim();

        if !rest.is_empty() && !rest.starts_with(';') {
          return Err(Self::line_error(
            number,
            &format!("section [{name}] is followed by '{rest}'"),
          ));
        }

        if file.positions.contains_key(name) {
          return Err(Self::line_error(number, &format!("section [{name}] is declared twice")));
        }

        file.push_section(IniSection::new(name));

        continue;
      }

      let section: &mut IniSection = file
        .sections
        .last_mut()
        .ok_or_else(|| Self::line_error(number, "a field stands before any section"))?;
      let (key, value) = content.split_once('=').unwrap_or((content, ""));
      let key: &str = key.trim();
      let mut value: String = value.trim().to_owned();

      if key.is_empty() {
        return Err(Self::line_error(number, "a field has no key"));
      }

      if format.is_multiline_quoted {
        while IniField::is_quote_open(&value) {
          let (_, next) = lines
            .next()
            .ok_or_else(|| Self::line_error(number, &format!("field '{key}' leaves a quote open")))?;

          value.push_str(format.line_end);
          value.push_str(next);
        }

        value.truncate(value.trim_end().len());
      }

      let Some(earlier) = section.fields.iter_mut().find(|field| field.key == key) else {
        section.fields.push(IniField::new(key, value));

        continue;
      };

      if format.repeated_key == IniRepeatedKey::Refused {
        return Err(Self::line_error(
          number,
          &format!("field '{key}' is set twice in section [{}]", section.name),
        ));
      }

      file.overridden.push(IniOverride {
        section: section.name.clone(),
        key: key.to_owned(),
        value: std::mem::replace(&mut earlier.value, value),
        line: number,
      });
    }

    Ok(file)
  }

  /// Writes a plain file, creating its directories.
  ///
  /// # Errors
  ///
  /// Returns an error for the same reasons as [`Self::write_to_path_as`].
  pub fn write_to_path<P: AsRef<Path>>(&self, path: &P) -> XrfResult {
    self.write_to_path_as(path, &IniFormat::PLAIN)
  }

  /// Writes the file in `format` through a staged file, creating its directories.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::write_to_bytes_as`] refuses, or when the file cannot be written.
  pub fn write_to_path_as<P: AsRef<Path>>(&self, path: &P, format: &IniFormat) -> XrfResult {
    Ok(StagedFile::write_creating_directories(
      path.as_ref(),
      &self.write_to_bytes_as(format)?,
    )?)
  }

  /// Returns the bytes of a plain file.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::write_to_string_as`] refuses.
  pub fn write_to_bytes(&self) -> XrfResult<Vec<u8>> {
    self.write_to_bytes_as(&IniFormat::PLAIN)
  }

  /// Returns the bytes of the file in `format`.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::write_to_string_as`] refuses, or for a character the format's encoding cannot
  /// hold.
  pub fn write_to_bytes_as(&self, format: &IniFormat) -> XrfResult<Vec<u8>> {
    format.encoding.encode(self.write_to_string_as(format)?)
  }

  /// Returns the text of a plain file.
  ///
  /// # Errors
  ///
  /// Returns an error for what [`Self::write_to_string_as`] refuses.
  pub fn write_to_string(&self) -> XrfResult<String> {
    self.write_to_string_as(&IniFormat::PLAIN)
  }

  /// Returns the text in `format`'s layout; a sorted format writes sections and fields in `strcmp` order.
  ///
  /// # Errors
  ///
  /// Returns an error for anything that would not read back as written, such as a repeated section or key or an
  /// unclosed quote; the crate's README lists every case.
  pub fn write_to_string_as(&self, format: &IniFormat) -> XrfResult<String> {
    let mut text: String = String::new();
    let mut names: HashSet<&str> = HashSet::new();

    for section in Self::ordered(&self.sections, format, |section| &section.name) {
      Self::check_section_name(&section.name)?;

      if !names.insert(&section.name) {
        return Err(XrfError::invalid(format!(
          "Section [{}] is written twice",
          section.name
        )));
      }

      text.push('[');
      text.push_str(&section.name);
      text.push(']');
      text.push_str(format.line_end);

      let mut keys: HashSet<&str> = HashSet::new();

      for field in Self::ordered(&section.fields, format, |field| &field.key) {
        Self::check_field(&section.name, field, format)?;

        if !keys.insert(&field.key) {
          return Err(XrfError::invalid(format!(
            "Key {} is written twice in section [{}]",
            field.key, section.name
          )));
        }

        Self::push_field(&mut text, field, format);
        text.push_str(format.line_end);
      }

      if let Some(section_end) = format.section_end {
        text.push_str(section_end);
        text.push_str(format.line_end);
      }
    }

    Ok(text)
  }

  /// Returns the items in write order: as given, or sorted by name as `strcmp` compares the encoded bytes.
  fn ordered<'a, T>(items: &'a [T], format: &IniFormat, name: impl Fn(&'a T) -> &'a String) -> Vec<&'a T> {
    let mut ordered: Vec<&'a T> = items.iter().collect();

    if format.is_sorted {
      ordered.sort_by_cached_key(|item| format.encoding.encode_sort_key(name(item)));
    }

    ordered
  }

  /// Writes one field as `save_as` does, `%*s%-*s = %-*s` trimmed at the right.
  ///
  /// The key is padded to the column width in characters. The value is not padded, since the trim would remove it.
  fn push_field(text: &mut String, field: &IniField, format: &IniFormat) {
    let start: usize = text.len();
    let padding: usize = format.column_width.saturating_sub(field.key.chars().count());

    text.extend(std::iter::repeat_n(' ', format.field_indent));
    text.push_str(&field.key);
    text.extend(std::iter::repeat_n(' ', padding));
    text.push_str(" = ");
    text.push_str(&field.value);

    let kept: usize = text[start..].trim_end_matches([' ', '\t']).len();

    text.truncate(start + kept);
  }

  fn check_section_name(name: &str) -> XrfResult {
    if name.is_empty() || name.contains(['[', ']', '\r', '\n']) {
      return Err(XrfError::invalid(format!(
        "Section name '{name}' would not read back as itself"
      )));
    }

    Ok(())
  }

  fn check_field(section: &str, field: &IniField, format: &IniFormat) -> XrfResult {
    let key: &str = &field.key;

    if key.is_empty() || key != key.trim() || key.contains(['=', '\r', '\n']) || key.starts_with([';', '[']) {
      return Err(XrfError::invalid(format!(
        "Key '{key}' in section [{section}] would not read back as itself"
      )));
    }

    if field.value != field.value.trim() {
      return Err(XrfError::invalid(format!(
        "Value of [{section}] {key} starts or ends with whitespace, which a read trims"
      )));
    }

    let mut is_quoted: bool = false;

    for character in field.value.chars() {
      match character {
        '"' => is_quoted = !is_quoted,
        '\r' | '\n' if !format.is_multiline_quoted || !is_quoted => {
          return Err(XrfError::invalid(format!(
            "Value of [{section}] {key} breaks a line outside a quoted string the format reads across lines"
          )));
        }
        _ => {}
      }
    }

    if is_quoted && format.is_multiline_quoted {
      return Err(XrfError::invalid(format!(
        "Value of [{section}] {key} has an unclosed quote, so a read would take the next lines into it"
      )));
    }

    Ok(())
  }

  fn line_error(number: usize, message: &str) -> XrfError {
    XrfError::invalid(format!("Line {number}: {message}"))
  }
}
