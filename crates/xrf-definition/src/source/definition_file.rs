use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_collections::hash_map::Entry;
use xrf_error::XrfError;
use xrf_ltx::{Ltx, LtxDocument, LtxItemKind, LtxKeyOperation, LtxSectionOperation, LtxSourceLine, LtxValue};

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_kind_parts::DefinitionKindParts;
use crate::source::definition_file_part::DefinitionFilePart;
use crate::source::definition_header_operation::DefinitionHeaderOperation;
use crate::source::definition_operation::DefinitionOperation;
use crate::source::definition_source::DefinitionSource;
use crate::source::definition_statement::DefinitionStatement;
use crate::source::definition_syntax::DefinitionSyntax;

/// Definition file parsed by itself: its headers with their lines, every name checked for spelling.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionFile {
  /// Its headers in the order written, none twice.
  pub(crate) parts: Vec<DefinitionFilePart>,
  /// Failure of each header that repeats an earlier one, left out of `parts`.
  pub(crate) repeats: DefinitionIssues,
}

impl DefinitionFile {
  /// Byte order mark that some editors put at the start of a UTF-8 file.
  const BYTE_ORDER_MARK: &'static [u8] = b"\xEF\xBB\xBF";

  /// Parses `source`, whose headers name definitions of the kinds in `kind_parts`.
  ///
  /// # Errors
  ///
  /// Returns each failure when anything in it does not parse. A file is taken whole or not at all, so the fields under a
  /// broken header are not reported as missing.
  pub(crate) fn parse(source: &DefinitionSource, kind_parts: &DefinitionKindParts) -> Result<Self, DefinitionIssues> {
    Self::parse_parts(source, Some(kind_parts))
  }

  /// Parses `source`, which holds the fields of one definition and no header, into one part.
  ///
  /// # Errors
  ///
  /// Returns each failure when anything in it does not parse, a header among them.
  pub(crate) fn parse_headerless(source: &DefinitionSource) -> Result<Self, DefinitionIssues> {
    Self::parse_parts(source, None)
  }

  /// Parses `source`, whose headers name definitions of the kinds in `kind_parts`; `None` for a file with no header.
  fn parse_parts(
    source: &DefinitionSource,
    kind_parts: Option<&DefinitionKindParts>,
  ) -> Result<Self, DefinitionIssues> {
    let file: Arc<str> = Arc::from(source.path.as_str());
    let locate = |line: u32| DefinitionLocation {
      file: Arc::clone(&file),
      line,
    };
    let document: LtxDocument = Self::read_document(&source.bytes, locate)?;
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut parts: Vec<DefinitionFilePart> = match kind_parts {
      Some(_) => Vec::new(),
      None => vec![DefinitionFilePart {
        key: DefinitionKey::UNNAMED,
        path: String::new(),
        operation: DefinitionHeaderOperation::Declare,
        location: locate(1),
        statements: Vec::new(),
      }],
    };
    // Lines under a header that does not parse are skipped, since the header is already reported.
    let mut is_skipping: bool = false;

    for (item, line) in document.get_items().iter().zip(document.get_source_lines()) {
      let line: LtxSourceLine<'_> = LtxSourceLine(line);
      let location: DefinitionLocation = locate(item.span.line);

      match &item.kind {
        LtxItemKind::Comment { .. } => {}
        LtxItemKind::Include { .. } => issues.push(DefinitionIssue::of_file(
          location,
          "a definition file includes no other: each is read on its own",
        )),
        LtxItemKind::Section {
          name,
          operation,
          parents,
          ..
        } => {
          let part: Result<DefinitionFilePart, String> = line
            .check_header()
            .and_then(|()| Self::read_header_operation(*operation, parents))
            .and_then(|operation| match kind_parts {
              Some(kind_parts) => Self::read_header(name, operation, location.clone(), kind_parts),
              None => Err(String::from(
                "this file takes no header: it holds the fields of one definition, which its path names",
              )),
            });

          is_skipping = part.is_err();

          match part {
            Ok(part) => parts.push(part),
            Err(message) => issues.push(DefinitionIssue::of_file(location, format!("[{name}]: {message}"))),
          }
        }
        LtxItemKind::Key {
          name, value, operation, ..
        } => {
          if is_skipping {
            continue;
          }

          let Some(part) = parts.last_mut() else {
            issues.push(DefinitionIssue::of_file(
              location,
              format!("'{name}' stands before any header, so it belongs to no definition"),
            ));

            continue;
          };

          let statements: Result<Vec<DefinitionStatement>, String> = line
            .check_comment(value.as_deref().unwrap_or_default())
            .and_then(|()| Self::read_statement(part, name, value.as_deref(), *operation, location.clone()))
            .and_then(|statement| statement.split(part.is_patch()));

          match statements {
            Ok(statements) => part.statements.extend(statements),
            Err(message) => issues.push(DefinitionIssue::of_field(&location, &part.key, name, message)),
          }
        }
      }
    }

    if issues.is_empty() {
      let repeats: DefinitionIssues = Self::drop_repeats(&mut parts);

      Ok(Self { parts, repeats })
    } else {
      Err(issues)
    }
  }

  /// Removes each of `parts` whose header repeats an earlier one, and returns the failure of each.
  fn drop_repeats(parts: &mut Vec<DefinitionFilePart>) -> DefinitionIssues {
    let mut written: HashMap<(&DefinitionKey, &str, DefinitionHeaderOperation), &DefinitionLocation> =
      HashMap::default();
    let mut repeats: DefinitionIssues = DefinitionIssues::default();
    let mut kept: Vec<bool> = Vec::with_capacity(parts.len());

    for part in parts.iter() {
      match written.entry((&part.key, &part.path, part.operation)) {
        Entry::Vacant(header) => {
          header.insert(&part.location);
          kept.push(true);
        }
        Entry::Occupied(first) => {
          kept.push(false);
          repeats.push(DefinitionIssue::of_definition(
            &part.location,
            &part.key,
            format!("this header is written already at {}", first.get()),
          ));
        }
      }
    }

    let mut kept = kept.into_iter();

    parts.retain(|_| kept.next().unwrap_or(true));

    repeats
  }

  /// Decodes and parses `bytes`, or returns the issue at the failing line, which `locate` places in the file.
  fn read_document(bytes: &[u8], locate: impl Fn(u32) -> DefinitionLocation) -> Result<LtxDocument, DefinitionIssues> {
    let refuse = |line: usize, message: String| -> DefinitionIssues {
      let mut issues: DefinitionIssues = DefinitionIssues::default();

      issues.push(DefinitionIssue::of_file(
        locate(u32::try_from(line).unwrap_or(u32::MAX)),
        message,
      ));

      issues
    };
    let bytes: &[u8] = bytes.strip_prefix(Self::BYTE_ORDER_MARK).unwrap_or(bytes);
    let text: &str = std::str::from_utf8(bytes).map_err(|error| {
      let breaks: usize = bytes[..error.valid_up_to()].iter().filter(|it| **it == b'\n').count();

      refuse(
        breaks + 1,
        String::from("the text is not UTF-8: save the file in that encoding"),
      )
    })?;

    Ltx::read_document_from_str_preserving_source(text).map_err(|error| match error {
      XrfError::Syntax { line, message, .. } => refuse(line, message),
      error => refuse(1, error.to_string()),
    })
  }

  /// Returns what a header with `operation` and `parents` does, or the reason it is refused.
  fn read_header_operation(
    operation: LtxSectionOperation,
    parents: &[Box<str>],
  ) -> Result<DefinitionHeaderOperation, String> {
    let operation: DefinitionHeaderOperation = match operation {
      LtxSectionOperation::Declare => DefinitionHeaderOperation::Declare,
      LtxSectionOperation::Override => DefinitionHeaderOperation::Patch,
      LtxSectionOperation::Delete => DefinitionHeaderOperation::Delete,
      LtxSectionOperation::SafeOverride => {
        return Err(String::from(
          "'@' would declare what is missing, which hides a misspelt name: mark a patch with '!'",
        ));
      }
    };

    if parents.is_empty() {
      Ok(operation)
    } else {
      Err(String::from(
        "a definition inherits from no other: write its fields out",
      ))
    }
  }

  /// Parses the header `name` into a part with no lines yet, or returns the reason it is refused.
  fn read_header(
    name: &str,
    operation: DefinitionHeaderOperation,
    location: DefinitionLocation,
    kind_parts: &DefinitionKindParts,
  ) -> Result<DefinitionFilePart, String> {
    DefinitionKey::check_path(name)?;

    let Some((kind, rest)) = name.split_once('.') else {
      return Err(String::from(
        "a header names a kind and a definition, split by a dot: [weapon.wpn_ak74]",
      ));
    };
    let (definition, path) = kind_parts.split_name(kind, rest);

    if operation == DefinitionHeaderOperation::Delete && !path.is_empty() {
      return Err(format!(
        "only a whole definition is deleted: unset a part of one in a patch, as '!{path}'"
      ));
    }

    Ok(DefinitionFilePart {
      key: DefinitionKey::new(kind, definition),
      path: String::from(path),
      operation,
      location,
      statements: Vec::new(),
    })
  }

  /// Parses the line `name` with its `value` under `part`, or returns the reason it is refused.
  fn read_statement(
    part: &DefinitionFilePart,
    name: &str,
    value: Option<&str>,
    operation: LtxKeyOperation,
    location: DefinitionLocation,
  ) -> Result<DefinitionStatement, String> {
    let path: String = if part.path.is_empty() {
      String::from(name)
    } else {
      format!("{}.{name}", part.path)
    };

    DefinitionKey::check_path(&path)?;

    if part.operation == DefinitionHeaderOperation::Delete {
      return Err(String::from("stands under a header that deletes the definition"));
    }

    if operation.is_patch() && !part.is_patch() {
      let reason: &str = if part.key == DefinitionKey::UNNAMED {
        "and a file with no header has nothing to change"
      } else {
        "which only a patch does: mark the header with '!'"
      };

      return Err(format!("'{}' changes a field, {reason}", operation.as_prefix()));
    }

    let value: LtxValue = match (operation, value.map(str::trim)) {
      (LtxKeyOperation::Set, None) => return Err(String::from("has no value: write 'name = value'")),
      (LtxKeyOperation::Delete, Some(_)) => {
        return Err(String::from("is unset and given a value at once: write one of the two"));
      }
      (_, text) => DefinitionSyntax::parse(text.unwrap_or_default())?,
    };
    let is_empty: bool = match &value {
      LtxValue::Text(text) => text.is_empty(),
      LtxValue::List(items) => items.is_empty(),
      LtxValue::Record(_) => false,
    };

    if is_empty && matches!(operation, LtxKeyOperation::ListAppend | LtxKeyOperation::ListRemove) {
      return Err(String::from("names nothing to add or remove"));
    }

    Ok(DefinitionStatement {
      path,
      operation: DefinitionOperation::of(operation),
      value,
      location,
    })
  }
}
