use std::fmt::Write;

use xrf_collections::BTreeSet;
use xrf_ltx::is_value_kept;

use crate::source::definition_record::DefinitionRecord;
use crate::write::written_field::WrittenField;
use crate::write::written_part::WrittenPart;

/// Definition in its written form, without a name, so two that differ only in name are equal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WrittenDefinition {
  kind: &'static str,
  parts: Vec<WrittenPart>,
  issues: Vec<String>,
}

impl WrittenDefinition {
  /// Width of the widest record written on one line, in bytes.
  const WIDTH: usize = 120;

  /// Groups `fields` under their headers, in the order their parts first appear.
  pub(crate) fn new(kind: &'static str, fields: &[WrittenField], issues: Vec<String>) -> Self {
    let mut told: BTreeSet<&str> = BTreeSet::new();
    let parts: Vec<WrittenPart> = fields
      .iter()
      .filter(|field| told.insert(&field.part))
      .map(|WrittenField { part, .. }| WrittenPart {
        name: part.clone(),
        lines: Self::format_lines(&fields.iter().filter(|field| field.part == *part).collect::<Vec<_>>()),
      })
      .collect();

    Self { kind, parts, issues }
  }

  /// Returns the lines of one part's `fields`: a line for each record that fits one, and for each other field.
  fn format_lines(fields: &[&WrittenField]) -> Vec<String> {
    let mut joined: BTreeSet<&str> = BTreeSet::new();
    let mut lines: Vec<String> = Vec::new();

    for field in fields {
      let record: Option<&str> = field.get_record();

      if record.is_some_and(|record| joined.contains(record)) {
        continue;
      }

      if let Some(record) = record
        && let Some(line) = Self::format_record(record, fields)
      {
        joined.insert(record);
        lines.push(line);
      } else {
        lines.push(format!("{} = {}", field.name, field.text));
      }
    }

    lines
  }

  /// Returns the record at `path` as one line, or `None` when its fields are written better or only one by one.
  ///
  /// That is a record of one field, one holding parts or records of its own, one wider than [`Self::WIDTH`], or one
  /// with a text that would not read back.
  fn format_record(path: &str, fields: &[&WrittenField]) -> Option<String> {
    let prefix: String = format!("{path}.");
    let held: Vec<(&str, &WrittenField)> = fields
      .iter()
      .filter_map(|field| Some((field.name.strip_prefix(&prefix)?, *field)))
      .collect();

    if held.len() < 2 || held.iter().any(|(name, _)| name.contains('.')) {
      return None;
    }

    let texts: Vec<String> = held
      .iter()
      .map(|(name, field)| {
        if field.is_split {
          format!("{name} = [{}]", field.text)
        } else {
          format!("{name} = {}", field.text)
        }
      })
      .collect();
    let record: String = format!("{{ {} }}", texts.join(", "));
    let line: String = format!("{path} = {record}");
    let is_kept: bool = is_value_kept(&record)
      && DefinitionRecord::parse(&record).is_ok_and(|read| {
        read
          .fields
          .iter()
          .map(|field| (field.name, field.text))
          .eq(held.iter().map(|(name, field)| (*name, field.text.as_str())))
      });

    (is_kept && line.len() <= Self::WIDTH).then_some(line)
  }

  /// Returns the reasons the game would refuse the definition, one for each refused field; empty when it reads.
  pub fn get_issues(&self) -> &[String] {
    &self.issues
  }

  /// Returns the header path of a definition called `name`: `weapon.wpn_ak74`.
  pub fn get_header(&self, name: &str) -> String {
    format!("{}.{name}", self.kind)
  }

  /// Appends the definition to the file `text` under `name`, with a blank line before each header except the file's
  /// first.
  pub fn write(&self, name: &str, text: &mut String) {
    let header: String = self.get_header(name);

    if self.parts.is_empty() {
      Self::write_header(&header, text);
    }

    for WrittenPart { name: part, lines } in &self.parts {
      if part.is_empty() {
        Self::write_header(&header, text);
      } else {
        Self::write_header(&format!("{header}.{part}"), text);
      }

      for line in lines {
        // Writing to a `String` never fails.
        let _ = writeln!(text, "{line}");
      }
    }
  }

  fn write_header(path: &str, text: &mut String) {
    if !text.is_empty() {
      text.push('\n');
    }

    let _ = writeln!(text, "[{path}]");
  }
}
