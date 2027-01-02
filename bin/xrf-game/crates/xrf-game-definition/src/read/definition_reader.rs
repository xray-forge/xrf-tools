use std::borrow::Cow;

use xrf_collections::{BTreeMap, BTreeSet, OrderedMap};
use xrf_definition::{
  DefinitionEntry, DefinitionEntryField, DefinitionIssue, DefinitionIssues, DefinitionKey, DefinitionLocation,
  DefinitionReferenceUse, DefinitionSyntax,
};
use xrf_game_expression::{
  ExpressionField, ExpressionFieldValue, ExpressionFields, ExpressionParameter, ExpressionRead, ExpressionScope,
  ExpressionSource,
};
use xrf_ltx::LtxValue;

use crate::read::definition_field::DefinitionField;
use crate::read::definition_fields::DefinitionFields;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_read::DefinitionRead;
use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_field_schema::DefinitionFieldSchema;
use crate::schema::definition_path_error::DefinitionPathError;
use crate::schema::definition_presence::DefinitionPresence;
use crate::schema::definition_shape::DefinitionShape;
use crate::schema::definition_value_type::DefinitionValueType;

/// Reads the fields of one definition, or of a part of it, into Rust types.
///
/// A field that does not read is reported as an issue and reading continues, so all issues of a definition appear at
/// once.
pub struct DefinitionReader<'a> {
  key: &'a DefinitionKey,
  entry: &'a DefinitionEntry,
  /// Path of the part being read, empty at the definition itself.
  path: String,
  /// Names that conditions may use; `None` for a kind that holds none.
  scope: Option<ExpressionScope<'a>>,
  issues: &'a mut DefinitionIssues,
  references: &'a mut Vec<DefinitionReferenceUse>,
  /// Whether the part's amounts may be read while the game plays.
  takes_reads: bool,
  /// What the part's own fields read.
  reads: Vec<DefinitionRead>,
}

impl<'a> DefinitionReader<'a> {
  /// Reads `entry`, the definition `key`, into `T`, or returns `None` when it does not read. Its conditions may name
  /// what is in `scope`, and `takes_reads` is as for [`take_reads`](Self::take_reads).
  ///
  /// References to other definitions are added to `references`. A field `T` does not declare is a warning, and one
  /// written in another shape a failure.
  pub(crate) fn read_definition<T: DefinitionPart>(
    key: &'a DefinitionKey,
    entry: &'a DefinitionEntry,
    scope: Option<ExpressionScope<'a>>,
    takes_reads: bool,
    issues: &'a mut DefinitionIssues,
    references: &'a mut Vec<DefinitionReferenceUse>,
  ) -> Option<T> {
    let mut reader: Self = Self {
      key,
      entry,
      path: String::new(),
      scope,
      issues,
      references,
      takes_reads,
      reads: Vec::new(),
    };

    reader.check_fields::<T>();

    T::read(&mut reader)
  }

  /// Reads `field` of the reader's current part.
  pub fn read<T: DefinitionField>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    T::read(self, field)
  }

  /// Reads `field` as a part, whose own fields report anything missing.
  pub fn read_part<T: DefinitionPart>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    self.read_at(self.join(field.name))
  }

  /// Reads `field` as a numbered list of parts, in the order of their numbers; empty when left out.
  pub fn read_parts<T: DefinitionPart>(&mut self, field: &DefinitionFieldSchema) -> Option<Vec<T>> {
    let path: String = self.join(field.name);
    let numbers: BTreeSet<u32> = self.entry.list_numbers(&path);
    let records: Vec<Option<T>> = numbers
      .into_iter()
      .map(|number| self.read_at(format!("{path}.{number}")))
      .collect();

    records.into_iter().collect()
  }

  /// Reads `field` as parts by their names, in the order written; empty when left out.
  pub(crate) fn read_named_parts<T: DefinitionPart>(
    &mut self,
    field: &DefinitionFieldSchema,
  ) -> Option<OrderedMap<String, T>> {
    let path: String = self.join(field.name);
    let entry: &DefinitionEntry = self.entry;
    let parts: Vec<(String, Option<T>)> = entry
      .list_names(&path)
      .into_iter()
      .map(|name| (String::from(name), self.read_at(format!("{path}.{name}"))))
      .collect();

    parts.into_iter().map(|(name, part)| Some((name, part?))).collect()
  }

  /// Reads `field` as values by their names; empty when left out.
  pub(crate) fn read_named_values<T: DefinitionValue>(
    &mut self,
    field: &DefinitionFieldSchema,
  ) -> Option<BTreeMap<String, T>> {
    let path: String = self.join(field.name);
    let entry: &DefinitionEntry = self.entry;
    let values: Vec<Option<(String, T)>> = entry
      .list_under(&path)
      .map(|(name, written)| {
        let path: String = format!("{path}.{name}");
        let value: Option<T> = match Self::get_text(&written.value, field) {
          Ok(text) => self.parse(&text, field, &path, &written.location),
          Err(message) => self.refuse(&written.location, &path, message),
        };

        Some((String::from(name), value?))
      })
      .collect();

    values.into_iter().collect()
  }

  /// Reads `field` as values by the names of definitions of `kind`, to which each refers; empty when left out.
  pub(crate) fn read_reference_values<T: DefinitionValue>(
    &mut self,
    field: &DefinitionFieldSchema,
    kind: &'static str,
  ) -> Option<BTreeMap<String, T>> {
    let path: String = self.join(field.name);
    let entry: &DefinitionEntry = self.entry;

    for (name, written) in entry.list_under(&path) {
      self.references.push(DefinitionReferenceUse {
        target: DefinitionKey {
          kind: String::from(kind),
          name: String::from(name),
        },
        key: self.key.clone(),
        path: format!("{path}.{name}"),
        location: written.location.clone(),
      });
    }

    self.read_named_values(field)
  }

  /// Lets the part's conditions and actions name the fields of the event that `field` names, or of none when it is left
  /// out. Returns `false` for an event that is not declared, whose fields nothing tells.
  pub fn enter_event(&mut self, field: &DefinitionFieldSchema) -> bool {
    let Some(scope) = self.scope.as_mut() else {
      return true;
    };
    let path: String = if self.path.is_empty() {
      String::from(field.name)
    } else {
      format!("{}.{}", self.path, field.name)
    };
    let fields: Option<&'a [ExpressionField]> = match self.entry.get_field(&path) {
      Some(DefinitionEntryField {
        value: LtxValue::Text(name),
        ..
      }) => scope.events.and_then(|events| events.find_fields(name)),
      Some(_) => None,
      None => Some(&[]),
    };

    scope.fields = fields.unwrap_or_default();

    fields.is_some()
  }

  /// Returns what the part's conditions may name.
  pub fn get_scope(&self) -> Option<ExpressionScope<'a>> {
    self.scope
  }

  /// Returns the fields written in the part, by their paths inside it.
  pub fn list_fields(&self) -> DefinitionFields {
    self
      .entry
      .list_under(&self.path)
      .map(|(path, field)| (String::from(path), field.value.clone()))
      .collect()
  }

  /// Lets the part's own numbers, booleans, texts and names of definitions be read from a fact or from the event waited
  /// for, as those of an action are. Each is listed by [`list_reads`](Self::list_reads), and the part read with another
  /// value in its place.
  pub fn take_reads(&mut self) {
    self.takes_reads = true;
  }

  /// Returns what the part's own fields read while the game plays, of those read so far. Conditions are not among them.
  pub fn list_reads(&self) -> &[DefinitionRead] {
    &self.reads
  }

  /// Reports a failure of the part as a whole that only its type can find, such as two fields that do not go together.
  pub fn push_part_failure(&mut self, message: impl Into<String>) {
    let location: DefinitionLocation = self.entry.locate(&self.path).clone();

    self
      .issues
      .push(DefinitionIssue::of_field(&location, self.key, &self.path, message));
  }

  /// Returns whether the part has `name`, as a value or as fields under it.
  pub(crate) fn has(&self, name: &str) -> bool {
    self.entry.holds(&self.join(name))
  }

  /// Reads `field` as one value, or as its default when left out.
  pub(crate) fn read_value<T: DefinitionValue>(&mut self, field: &DefinitionFieldSchema) -> Option<T> {
    let path: String = self.join(field.name);

    if let Some(DefinitionEntryField { value, location }) = self.entry.get_field(&path) {
      return match Self::get_text(value, field) {
        Ok(text) => self.parse(&text, field, &path, location),
        Err(message) => self.refuse(location, &path, message),
      };
    }

    if let DefinitionPresence::Default(text) = field.presence {
      // Bounds are checked here too, so a default its own field refuses is reported.
      return self.parse(text, field, &path, self.entry.get_location());
    }

    // Written as if it held fields of its own, which the check of the fields reports.
    if self.entry.holds(&path) {
      return None;
    }

    if let Some(location) = self.entry.find_unset(&path) {
      return self.refuse(location, &path, "is missing, as this line takes it away");
    }

    // A field missing from a part is reported at the part's first written line, otherwise at the definition's header.
    let location: DefinitionLocation = if self.path.is_empty() {
      self.entry.get_location().clone()
    } else {
      self.entry.locate(&self.path).clone()
    };

    self.refuse(&location, &path, "is missing")
  }

  /// Reads `field` as values split by commas, empty when left out.
  pub(crate) fn read_values<T: DefinitionValue>(&mut self, field: &DefinitionFieldSchema) -> Option<Vec<T>> {
    let path: String = self.join(field.name);
    let Some(DefinitionEntryField { value, location }) = self.entry.get_field(&path) else {
      return Some(Vec::new());
    };

    match DefinitionSyntax::split_texts(value) {
      Ok(texts) => {
        let items: Vec<Option<T>> = texts
          .iter()
          .map(|text| self.parse(text, field, &path, location))
          .collect();

        items.into_iter().collect()
      }
      Err(message) => self.refuse(location, &path, message),
    }
  }

  /// Returns the one text of `value`: a position or a colour may write its numbers in square brackets.
  fn get_text<'v>(value: &'v LtxValue, field: &DefinitionFieldSchema) -> Result<Cow<'v, str>, String> {
    match value {
      LtxValue::Text(text) => Ok(Cow::Borrowed(text)),
      _ if field.shape.is_split() => Ok(Cow::Owned(DefinitionSyntax::split_texts(value)?.join(", "))),
      _ => Err(String::from(
        "holds one value, not a list; a text that starts with a bracket takes quotes",
      )),
    }
  }

  /// Reads the part at `path`.
  fn read_at<T: DefinitionPart>(&mut self, path: String) -> Option<T> {
    let mut reader: DefinitionReader<'_> = DefinitionReader {
      key: self.key,
      entry: self.entry,
      path,
      scope: self.scope,
      issues: self.issues,
      references: self.references,
      takes_reads: false,
      reads: Vec::new(),
    };

    T::read(&mut reader)
  }

  /// Reads `text`, written at `path`, as a value of `field` within its bounds, and records any definition it refers to.
  fn parse<T: DefinitionValue>(
    &mut self,
    text: &str,
    field: &DefinitionFieldSchema,
    path: &str,
    location: &DefinitionLocation,
  ) -> Option<T> {
    let given: Option<String> = match self.find_given::<T>(text, field) {
      Some(Ok(given)) => Some(given),
      Some(Err(message)) => return self.refuse(location, path, message),
      None => None,
    };

    if given.is_none()
      && let Some(stand_in) = self.read_later(text, field, path)
    {
      return stand_in
        .map_err(|message| self.refuse::<T>(location, path, message))
        .ok();
    }

    let text: &str = given.as_deref().unwrap_or(text);

    let value: Result<T, String> =
      T::parse_in(text, self.scope).and_then(|value| field.check_bounds(text).map(|()| value));

    match value {
      Ok(value) => {
        if let Some(target) = value.get_reference() {
          self.references.push(DefinitionReferenceUse {
            target,
            key: self.key.clone(),
            path: String::from(path),
            location: location.clone(),
          });
        }

        Some(value)
      }
      Err(message) => self.refuse(location, path, message),
    }
  }

  /// Returns whether `field`, one of `T`, takes the value of `text`, which reads `parameter` or what changes as the
  /// game plays. The structure of a definition is written out: its lists, and its texts outside a call.
  fn takes_read<T: DefinitionValue>(
    &self,
    field: &DefinitionFieldSchema,
    parameter: Option<&ExpressionParameter>,
  ) -> bool {
    !matches!(field.shape, DefinitionShape::List(_))
      && (self.takes_reads || (parameter.is_some() && !matches!(T::describe(), DefinitionValueType::Text)))
  }

  /// Returns the value of the parameter that `text` reads, as written out, once the parameters have values. `None` for
  /// a text that reads none, and for a `T` that finds the value itself or takes none.
  fn find_given<T: DefinitionValue>(
    &self,
    text: &str,
    field: &DefinitionFieldSchema,
  ) -> Option<Result<String, String>> {
    let scope: ExpressionScope<'_> = self.scope?;
    let values: &ExpressionFields = scope.values?;
    let parameter: &ExpressionParameter = scope.find_parameter(text)?;

    if !self.takes_read::<T>(field, Some(parameter)) {
      return None;
    }

    T::stand_in(text, &field.bounds)?;

    Some(match values.get(text) {
      Some(ExpressionFieldValue::Text(value)) => Ok(format!("\"{value}\"")),
      Some(value) => Ok(value.to_string()),
      None => Err(format!("'{text}' is none, and a value stands here")),
    })
  }

  /// Keeps what `text`, written at `path`, reads while the game plays, and returns what holds its place until then, or
  /// the reason that `field` takes no such value. `None` for a text to read as it is written.
  fn read_later<T: DefinitionValue>(
    &mut self,
    text: &str,
    field: &DefinitionFieldSchema,
    path: &str,
  ) -> Option<Result<T, String>> {
    let scope: ExpressionScope<'_> = self.scope?;

    ExpressionSource::split(text)?;

    let parameter: Option<&ExpressionParameter> = scope.find_parameter(text);
    let stand_in: Option<T> = T::stand_in(text, &field.bounds).filter(|_| self.takes_read::<T>(field, parameter));

    if stand_in.is_none() && !T::KEEPS_READS {
      return None;
    }

    let read: ExpressionRead = match ExpressionRead::read(text, scope) {
      Ok(read) => read,
      // What takes no such value says so itself.
      Err(problem) => return stand_in.map(|_| Err(problem)),
    };

    if stand_in.is_some()
      && let Some(problem) = T::describe().find_read_problem(&read, text, scope)
    {
      return Some(Err(problem));
    }

    if stand_in.is_some() && parameter.is_some_and(|parameter| parameter.is_optional) {
      return Some(Err(format!(
        "'{text}' may be none, and a value stands here: declare its type without '?'"
      )));
    }

    self.reads.push(DefinitionRead {
      path: String::from(path.strip_prefix(&format!("{}.", self.path)).unwrap_or(path)),
      read,
      is_filled_later: stand_in.is_some(),
    });

    stand_in.map(Ok)
  }

  /// Reports why the field at `path` does not read, and returns the nothing it reads as.
  fn refuse<T>(&mut self, location: &DefinitionLocation, path: &str, message: impl Into<String>) -> Option<T> {
    self
      .issues
      .push(DefinitionIssue::of_field(location, self.key, path, message));

    None
  }

  /// Reports each written field that `T` does not declare, or declares in another shape, once at its first line.
  fn check_fields<T: DefinitionPart>(&mut self) {
    let mut told: BTreeMap<String, DefinitionIssue> = BTreeMap::new();
    let find_text = |path: &str| -> Option<String> {
      match &self.entry.get_field(path)?.value {
        LtxValue::Text(text) => Some(text.clone()),
        _ => None,
      }
    };

    for (path, DefinitionEntryField { location, .. }) in self.entry.list_fields() {
      let Err(error) = T::describe().find_field(path, &find_text) else {
        continue;
      };
      let issue: DefinitionIssue = DefinitionIssue::of_field(location, self.key, error.get_path(), error.describe());
      let issue: DefinitionIssue = match error {
        DefinitionPathError::Misshapen { .. } => issue,
        DefinitionPathError::Unknown { .. } => issue.into_warning(),
        // The field that picks the variant is reported itself, as missing or as no such word.
        DefinitionPathError::Unpicked { .. } => continue,
      };

      let first: &mut DefinitionIssue = told
        .entry(issue.field.clone().unwrap_or_default())
        .or_insert_with(|| issue.clone());

      if issue.location < first.location {
        *first = issue;
      }
    }

    for issue in told.into_values() {
      self.issues.push(issue);
    }
  }

  /// Returns the whole path of `name` in the reader's current part.
  fn join(&self, name: &str) -> String {
    if self.path.is_empty() {
      String::from(name)
    } else {
      format!("{}.{name}", self.path)
    }
  }
}
