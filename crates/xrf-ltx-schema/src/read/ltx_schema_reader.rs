use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_error::XrfError;
use xrf_ltx::{Ltx, LtxDocument, LtxItemKind, LtxSourceLine};

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::keyword::ltx_schema_keyword_place::LtxSchemaKeywordPlace;
use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::read::declaration::ltx_schema_builder::LtxSchemaBuilder;
use crate::read::declaration::ltx_schema_declaration::LtxSchemaDeclaration;
use crate::read::ltx_schema_issue::LtxSchemaIssue;
use crate::read::ltx_schema_reading::LtxSchemaReading;
use crate::read::source::ltx_schema_inheritance::{LtxSchemaInheritance, LtxSchemaLines};
use crate::read::source::ltx_schema_inherited_line::LtxSchemaInheritedLine;
use crate::read::source::ltx_schema_line::LtxSchemaLine;
use crate::read::source::ltx_schema_section::LtxSchemaSection;
use crate::rules::ltx_schema_defect::LtxSchemaDefect;
use crate::rules::ltx_schema_rules::LtxSchemaRules;

/// Reader of `*.schema.ltx` files, which may name each other's schemas in any order.
#[derive(Clone, Debug, Default)]
pub struct LtxSchemaReader {
  sections: BTreeMap<String, LtxSchemaSection>,
  issues: Vec<LtxSchemaIssue>,
  /// Whether a schema was lost with a file or a header that does not read.
  is_partial: bool,
}

impl LtxSchemaReader {
  /// Version of the language that this reader knows.
  const DIALECT: &'static str = "1";

  /// Adds the file at `path`, which holds `text`.
  ///
  /// A file that does not parse, or is of another dialect, adds none of its schemas.
  pub fn add_text(&mut self, path: &str, text: &str) {
    // Some editors put a byte order mark at the start of a file.
    let text: &str = text.strip_prefix('\u{feff}').unwrap_or(text);

    match Ltx::read_document_from_str_preserving_source(text) {
      Ok(document) => self.add_document(path, &document),
      Err(error) => {
        self.refuse_whole(match error {
          XrfError::Syntax { line, message, .. } => {
            Self::create_file_issue(path, u32::try_from(line).unwrap_or(u32::MAX), message)
          }
          error => Self::create_file_issue(path, 1, error.to_string()),
        });
      }
    }
  }

  /// Adds the file at `path`, parsed as `document` with its lines as written.
  fn add_document(&mut self, path: &str, document: &LtxDocument) {
    if let Err(issue) = Self::check_dialect(path, document) {
      return self.refuse_whole(issue);
    }

    let file: Arc<str> = Arc::from(path);
    // Lines under a header that is no schema are skipped, since the header is reported.
    let mut section: Option<LtxSchemaSection> = None;

    for (item, source) in document.get_items().iter().zip(document.get_source_lines()) {
      let source: LtxSourceLine<'_> = LtxSourceLine(source);
      let line: u32 = item.span.line;

      match &item.kind {
        LtxItemKind::Comment { .. } => {}
        LtxItemKind::Include { .. } => {
          self.issues.push(Self::create_file_issue(
            path,
            line,
            "a schema file includes no other: all of them are read together",
          ));
        }
        LtxItemKind::Section {
          name,
          operation,
          parents,
          ..
        } => {
          self.finish_section(section.take());

          if let Err(message) = source.check_header() {
            self.refuse_whole(Self::create_file_issue(path, line, format!("[{name}]: {message}")));

            continue;
          }

          match name.strip_prefix('$') {
            Some(schema) if !schema.is_empty() && !operation.is_patch() => {
              let written: LtxSchemaSection = LtxSchemaSection {
                name: Arc::from(LtxSchemaDeclaration::read_schema_name(schema)),
                path: Arc::clone(&file),
                line,
                parents: parents
                  .iter()
                  .map(|parent| LtxSchemaDeclaration::read_schema_name(parent.strip_prefix('$').unwrap_or(parent)))
                  .collect(),
                lines: Vec::new(),
              };

              for parent in parents.iter().filter(|parent| !parent.starts_with('$')) {
                self
                  .issues
                  .push(written.create_issue(format!("inherits '{parent}', and the name of a schema starts with '$'")));
              }

              section = Some(written);
            }
            _ => {
              self.refuse_whole(Self::create_file_issue(
                path,
                line,
                format!(
                  "{}[{name}] is no schema: its header is '[$name]'",
                  operation.as_prefix()
                ),
              ));
            }
          }
        }
        LtxItemKind::Key {
          name, value, operation, ..
        } => {
          let Some(section) = &mut section else {
            continue;
          };
          let written: LtxSchemaLine = LtxSchemaLine {
            schema: Arc::clone(&section.name),
            path: Arc::clone(&file),
            name: format!("{}{}", operation.as_prefix(), name.trim()),
            text: String::from(value.as_deref().unwrap_or_default().trim()),
            line,
          };

          if let Err(message) = source.check_comment(value.as_deref().unwrap_or_default()) {
            self.issues.push(written.create_issue(message));
          }

          if operation.is_patch() {
            self
              .issues
              .push(written.create_issue("changes another line, which a schema file does not"));
          } else if let Some(first) = section.find_line(&written.name) {
            self
              .issues
              .push(written.create_issue(format!("is written already, on line {}", first.line)));
          } else {
            section.lines.push(written);
          }
        }
      }
    }

    self.finish_section(section);
  }

  /// Reads the schemas of every file added.
  pub fn read(mut self) -> LtxSchemaReading {
    let mut schemas: LtxSchemaSet = LtxSchemaSet::default();
    let mut issues: Vec<LtxSchemaIssue> = std::mem::take(&mut self.issues);
    let mut inheritance: LtxSchemaInheritance<'_> = LtxSchemaInheritance::new(&self.sections);

    for (name, section) in &self.sections {
      let mut schema: LtxSchema = LtxSchemaBuilder::build(section, &inheritance.collect(section), &mut issues);

      let is_loop: bool = inheritance.is_loop(section);
      let unknown: Option<String> = inheritance.find_unknown_parent(section);

      if is_loop || unknown.is_some() {
        // What the parent declares is unknown, so any field may be one of its own.
        schema.rest = Some(LtxSchemaBuilder::create_any());
      }

      if is_loop {
        issues.push(section.create_issue("inherits itself"));
      } else if let Some(message) = unknown.filter(|_| !self.is_partial) {
        issues.push(section.create_issue(message));
      }

      schemas.insert(name, schema);
    }

    for (name, section) in &self.sections {
      Self::drop_outdated(name, &inheritance.collect(section), &mut schemas);
    }

    for defect in LtxSchemaRules::check(&schemas) {
      // A schema lost with a file or a header is reported there, and not where it is named.
      let is_told: bool = defect.is_unresolved && self.is_partial;

      if let Some(section) = self.sections.get(&defect.schema).filter(|_| !is_told) {
        issues.push(Self::locate_defect(section, &inheritance.collect(section), &defect));
      }

      if let Some(schema) = schemas.schemas.get_mut(&defect.schema) {
        LtxSchemaBuilder::open_declaration(schema, &defect);
      }
    }

    // An issue of a whole file or schema, or of a line about a schema itself, may have cost a schema or its kind.
    schemas.is_partial = issues
      .iter()
      .any(|issue| issue.field.as_deref().is_none_or(|name| name.starts_with('@')));

    // A schema reports the lines it inherits too, each at the line of the parent that writes it.
    issues.sort();
    issues.dedup();

    LtxSchemaReading { schemas, issues }
  }

  /// Checks that the document is of the dialect this reader knows, and has no other line above its first schema.
  fn check_dialect(path: &str, document: &LtxDocument) -> Result<(), LtxSchemaIssue> {
    let mut is_known: bool = false;

    for item in document.get_items() {
      match &item.kind {
        LtxItemKind::Section { .. } => break,
        LtxItemKind::Key {
          name, value, operation, ..
        } => {
          let name: String = format!("{}{}", operation.as_prefix(), name.trim());

          LtxSchemaKeyword::find(LtxSchemaKeywordPlace::File, &name)
            .map_err(|message| Self::create_file_issue(path, item.span.line, message))?;

          let dialect: &str = value.as_deref().unwrap_or_default().trim();

          if dialect != Self::DIALECT {
            return Err(Self::create_file_issue(
              path,
              item.span.line,
              format!(
                "the file is of dialect '{dialect}', and this reader knows {}",
                Self::DIALECT
              ),
            ));
          }

          is_known = true;
        }
        LtxItemKind::Comment { .. } | LtxItemKind::Include { .. } => {}
      }
    }

    if is_known {
      Ok(())
    } else {
      Err(Self::create_file_issue(
        path,
        1,
        format!(
          "the file names no dialect: start it with '@dialect = {}'",
          Self::DIALECT
        ),
      ))
    }
  }

  /// Reports `issue`, for which a whole file or a schema is left out.
  fn refuse_whole(&mut self, issue: LtxSchemaIssue) {
    self.is_partial = true;
    self.issues.push(issue);
  }

  /// Creates an issue of the file at `path`, outside any schema.
  fn create_file_issue(path: &str, line: u32, message: impl Into<String>) -> LtxSchemaIssue {
    LtxSchemaIssue {
      path: String::from(path),
      line,
      schema: None,
      field: None,
      message: message.into(),
    }
  }

  /// Keeps a schema once its last line is read, unless another has its name.
  fn finish_section(&mut self, section: Option<LtxSchemaSection>) {
    let Some(section) = section else {
      return;
    };

    match self.sections.get(&*section.name) {
      Some(first) => {
        let message: String = format!("is declared already, at {}:{}", first.path, first.line);

        self.issues.push(section.create_issue(message));
      }
      None => {
        self.sections.insert(String::from(&*section.name), section);
      }
    }
  }

  /// Takes from the schema `name` the mapping of each word that its field no longer has, since a nearer schema wrote the
  /// field anew.
  fn drop_outdated(name: &str, lines: &LtxSchemaLines<'_>, schemas: &mut LtxSchemaSet) {
    for LtxSchemaInheritedLine { line, .. } in lines.values().filter(|inherited| inherited.is_outdated) {
      let (field, Some(rest)) = line.split_name() else {
        continue;
      };
      let Some((_, word)) = rest
        .split_once('.')
        .filter(|(keyword, _)| *keyword == LtxSchemaKeyword::Mapping.as_name())
      else {
        continue;
      };
      let is_gone: bool = schemas
        .get(name)
        .and_then(|schema| schema.fields.get(field))
        .is_some_and(|field| {
          !schemas
            .list_enum_values(&field.value)
            .iter()
            .any(|value| value.name == word)
        });

      if is_gone
        && let Some(field) = schemas
          .schemas
          .get_mut(name)
          .and_then(|schema| schema.fields.get_mut(field))
      {
        field.mapping.remove(word);
      }
    }
  }

  /// Returns the issue of `defect` at the line that writes the declaration, in the schema or in a parent.
  fn locate_defect(section: &LtxSchemaSection, lines: &LtxSchemaLines<'_>, defect: &LtxSchemaDefect) -> LtxSchemaIssue {
    let name: String = defect.get_line_name();

    section
      .find_line(&name)
      .or_else(|| lines.get(name.as_str()).map(|inherited| inherited.line))
      .map_or_else(
        || section.create_issue(&defect.message),
        |line| line.create_issue(&defect.message),
      )
  }
}
