use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::LtxSourceEditor;

use crate::edit::definition_source_field::DefinitionSourceField;
use crate::issue::definition_issues::DefinitionIssues;
use crate::schema::definition_kind_schema::DefinitionKindSchema;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_schema::DefinitionSchema;
use crate::source::definition_file::DefinitionFile;
use crate::source::definition_source::DefinitionSource;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_key::DefinitionKey;

/// Editor of the definitions one file declares. Lines it does not change keep their text, comments and order.
///
/// It checks one field at a time against the schema, so a missing reference is found only by a load. Patches (`!`) are
/// left alone.
#[derive(Clone, Debug)]
pub struct DefinitionSourceEditor<'a> {
  kinds: &'a [DefinitionKindSchema],
  editor: LtxSourceEditor,
  /// Whether the file opens with a UTF-8 byte order mark.
  is_marked: bool,
}

impl<'a> DefinitionSourceEditor<'a> {
  /// Creates an editor of `source`, whose definitions are of `kinds`.
  ///
  /// # Errors
  ///
  /// Returns an error listing everything in the file that does not read.
  pub fn new(source: &DefinitionSource, kinds: &'a [DefinitionKindSchema]) -> XrfResult<Self> {
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    if DefinitionFile::parse(source, &mut issues).is_none() {
      let issues: Vec<String> = issues.iter().map(ToString::to_string).collect();

      return Err(XrfError::invalid(issues.join("\n")));
    }

    let bytes: &[u8] = DefinitionFile::strip_mark(&source.bytes);
    let text: &str = std::str::from_utf8(bytes)
      .map_err(|error| XrfError::invalid(format!("{} is not UTF-8: {error}", source.path)))?;

    Ok(Self {
      kinds,
      editor: LtxSourceEditor::new(text)?,
      is_marked: bytes.len() < source.bytes.len(),
    })
  }

  /// Returns the edited file.
  pub fn to_bytes(&self) -> Vec<u8> {
    let mark: &[u8] = if self.is_marked {
      DefinitionFile::BYTE_ORDER_MARK
    } else {
      &[]
    };

    [mark, self.editor.get_text().as_bytes()].concat()
  }

  /// Sets the field at `path` of the definition `key`. A new field goes under the nearest header, which is added when
  /// there is none. `value` is written as given, so text holding `;` or `//` needs its quotes.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when the file does not declare `key`, the field is unknown, it does not
  /// take `value`, or its record would leave a gap in the list.
  pub fn set(&mut self, key: &DefinitionKey, path: &str, value: &str) -> XrfResult {
    let schema: &DefinitionSchema = self.get_schema(key)?;
    let fields: Vec<DefinitionSourceField> = self.list_fields(key)?;

    schema
      .find_field(path)
      .map_err(|error| Self::refuse(key, error.get_path(), &error.describe()))?
      .check_text(value)
      .map_err(|message| Self::refuse(key, path, &message))?;

    let paths: BTreeSet<&str> = fields.iter().map(|field| field.path.as_str()).collect();

    for record in schema.list_optional_parts(path) {
      if let Some((list, number)) = Self::split_record(&record)
        && !Self::holds(&paths, &record)
      {
        let next: String = Self::find_next_number(&paths, list).to_string();

        if number != next {
          return Err(Self::refuse(
            key,
            &record,
            &format!("the next record of the list is {next}: records are numbered with no gap"),
          ));
        }
      }
    }

    if let Some(field) = fields.iter().find(|field| field.path == path) {
      return self.editor.set(&field.section, &field.name, value);
    }

    let places: Vec<DefinitionSourceField> = Self::list_places(key, path);

    if let Some(place) = places
      .iter()
      .rev()
      .find(|place| self.editor.has_section(&place.section))
    {
      return self.editor.set(&place.section, &place.name, value);
    }

    // As in a written definition, a list has one header and its lines start with the record's number.
    let place: &DefinitionSourceField = places
      .iter()
      .rev()
      .find(|place| !place.section.split('.').skip(2).any(DefinitionEntry::is_numbered))
      .unwrap_or(&places[0]);

    let before: LtxSourceEditor = self.editor.clone();
    let written: XrfResult = self
      .add_header(key, &place.section)
      .and_then(|()| self.editor.set(&place.section, &place.name, value));

    // Removes the header added for a refused value.
    if written.is_err() {
      self.editor = before;
    }

    written
  }

  /// Removes the field, part, list or record at `path` of the definition `key`, so its default returns. The last field
  /// of an optional part is set to its default instead, since removing it would remove the part.
  ///
  /// # Errors
  ///
  /// Returns an error, and changes nothing, when the file does not declare `key`, `path` is unknown, the field has no
  /// default, or a later record follows the one removed.
  pub fn unset(&mut self, key: &DefinitionKey, path: &str) -> XrfResult {
    let schema: &DefinitionSchema = self.get_schema(key)?;
    let (removed, kept): (Vec<DefinitionSourceField>, Vec<DefinitionSourceField>) = self
      .list_fields(key)?
      .into_iter()
      .partition(|field| Self::is_in(&field.path, path));

    // An unknown field can be removed where the file writes it.
    if removed.is_empty() {
      return match schema.find_field(path) {
        Err(error) if error.is_unknown() => Err(Self::refuse(key, error.get_path(), &error.describe())),
        _ => Ok(()),
      };
    }

    let kept: BTreeSet<&str> = kept.iter().map(|field| field.path.as_str()).collect();

    for field in &removed {
      let parts: Vec<String> = schema.list_optional_parts(&field.path);
      let presence: Option<DefinitionPresence> = schema.find_field(&field.path).ok().map(|field| field.presence);

      if presence == Some(DefinitionPresence::Required) && !parts.iter().any(|part| Self::is_in(part, path)) {
        return Err(Self::refuse(
          key,
          &field.path,
          "has no default, so it has to be written",
        ));
      }

      if field.path == path
        && let Some(DefinitionPresence::Default(default)) = presence
        && parts.iter().any(|part| !Self::holds(&kept, part))
      {
        return self.editor.set(&field.section, &field.name, default);
      }

      for part in &parts {
        if let Some((list, number)) = Self::split_record(part)
          && !Self::holds(&kept, part)
          && number
            .parse::<u32>()
            .is_ok_and(|number| Self::holds(&kept, &format!("{list}.{}", number.saturating_add(1))))
        {
          return Err(Self::refuse(
            key,
            part,
            "stands before another record: records are numbered with no gap, so the last goes first",
          ));
        }
      }
    }

    self.remove(key, &removed)
  }

  /// Removes the lines of `fields` and the part headers left empty. The definition stays declared.
  fn remove(&mut self, key: &DefinitionKey, fields: &[DefinitionSourceField]) -> XrfResult {
    let own: String = key.to_string();
    let sections: BTreeSet<&str> = fields.iter().map(|field| field.section.as_str()).collect();

    for DefinitionSourceField { section, name, .. } in fields {
      self.editor.remove(section, name)?;
    }

    let empty: Vec<&str> = sections
      .into_iter()
      .filter(|section| *section != own && self.editor.list_fields(section).next().is_none())
      .collect();

    if empty.len() == self.list_headers(key).len() {
      self.add_header(key, &own)?;
    }

    empty
      .into_iter()
      .try_for_each(|section| self.editor.remove_empty_section(section))
  }

  /// Adds the header `section` after the last one of `key`.
  fn add_header(&mut self, key: &DefinitionKey, section: &str) -> XrfResult {
    let last: String = self
      .list_headers(key)
      .last()
      .map(|header| String::from(*header))
      .ok_or_else(|| Self::refuse_undeclared(key))?;

    self.editor.add_section_after(&last, section)
  }

  /// Returns every field `key` writes, in the order of the file.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not declare `key`.
  fn list_fields(&self, key: &DefinitionKey) -> XrfResult<Vec<DefinitionSourceField>> {
    let own: String = key.to_string();
    let headers: Vec<&str> = self.list_headers(key);

    if headers.is_empty() {
      return Err(Self::refuse_undeclared(key));
    }

    Ok(
      headers
        .into_iter()
        .flat_map(|section| self.editor.list_fields(section).map(move |name| (section, name)))
        .map(|(section, name)| DefinitionSourceField {
          section: String::from(section),
          name: String::from(name),
          path: match section[own.len()..].strip_prefix('.') {
            Some(part) => format!("{part}.{name}"),
            None => String::from(name),
          },
        })
        .collect(),
    )
  }

  /// Returns the headers that write `key`, in the order of the file.
  fn list_headers(&self, key: &DefinitionKey) -> Vec<&str> {
    let own: String = key.to_string();

    self
      .editor
      .list_sections()
      .filter(|section| Self::is_in(section, &own))
      .collect()
  }

  /// Returns each way to write the field at `path` of `key`, from the definition's own header to the deepest.
  fn list_places(key: &DefinitionKey, path: &str) -> Vec<DefinitionSourceField> {
    let create = |section: String, name: &str| DefinitionSourceField {
      section,
      name: String::from(name),
      path: String::from(path),
    };

    std::iter::once(create(key.to_string(), path))
      .chain(
        path
          .match_indices('.')
          .map(|(dot, _)| create(format!("{key}.{}", &path[..dot]), &path[dot + 1..])),
      )
      .collect()
  }

  /// Returns the schema of `key`'s kind.
  fn get_schema(&self, key: &DefinitionKey) -> XrfResult<&'static DefinitionSchema> {
    self
      .kinds
      .iter()
      .find(|kind| kind.name == key.kind)
      .map(|kind| kind.schema)
      .ok_or_else(|| XrfError::invalid(format!("[{key}]: nothing reads definitions of kind '{}'", key.kind)))
  }

  /// Returns the list and number of the record at `path`, or `None` when it is not a record.
  fn split_record(path: &str) -> Option<(&str, &str)> {
    path
      .rsplit_once('.')
      .filter(|(_, number)| DefinitionEntry::is_numbered(number))
  }

  /// Returns the number of the next record of `list`.
  fn find_next_number(paths: &BTreeSet<&str>, list: &str) -> u32 {
    (1..)
      .find(|number| !Self::holds(paths, &format!("{list}.{number}")))
      .unwrap_or(u32::MAX)
  }

  /// Whether any of `paths` is `path` or under it.
  fn holds(paths: &BTreeSet<&str>, path: &str) -> bool {
    paths.iter().any(|written| Self::is_in(written, path))
  }

  /// Whether `path` is `parent` or under it.
  fn is_in(path: &str, parent: &str) -> bool {
    path
      .strip_prefix(parent)
      .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
  }

  fn refuse(key: &DefinitionKey, path: &str, message: &str) -> XrfError {
    XrfError::invalid(format!("[{key}] {path}: {message}"))
  }

  fn refuse_undeclared(key: &DefinitionKey) -> XrfError {
    XrfError::not_found(format!("the file does not declare [{key}]"))
  }
}
