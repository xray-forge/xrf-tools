use std::sync::Arc;

use xrf_error::XrfError;
use xrf_ltx::{Ltx, LtxDocument, LtxItemKind, LtxKeyOperation, LtxSectionOperation};

use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::issue::definition_location::DefinitionLocation;
use crate::source::definition_file_part::DefinitionFilePart;
use crate::source::definition_source::DefinitionSource;
use crate::source::definition_statement::DefinitionStatement;
use crate::tree::definition_key::DefinitionKey;

/// Definition file parsed by itself: its headers with their lines, every name checked for spelling.
#[derive(Clone, Debug)]
pub(crate) struct DefinitionFile {
  pub(crate) parts: Vec<DefinitionFilePart>,
}

impl DefinitionFile {
  /// Byte order mark that some editors put at the start of a UTF-8 file.
  const BYTE_ORDER_MARK: &'static [u8] = b"\xEF\xBB\xBF";

  /// Parses `source`, or returns `None` when anything in it does not parse, adding each failure to `issues`.
  ///
  /// A file is taken whole or not at all, so the fields under a broken header are not reported as missing.
  pub(crate) fn parse(source: &DefinitionSource, issues: &mut DefinitionIssues) -> Option<Self> {
    let file: Arc<str> = Arc::from(source.path.as_str());
    let locate = |line: u32| DefinitionLocation {
      file: Arc::clone(&file),
      line,
    };
    let document: LtxDocument = match Self::read_document(&source.bytes) {
      Ok(document) => document,
      Err((line, message)) => {
        issues.push(DefinitionIssue::of_file(locate(line), message));

        return None;
      }
    };
    let failures: usize = issues.count_failures();
    let mut parts: Vec<DefinitionFilePart> = Vec::new();
    // Lines under a header that does not parse are skipped, since the header is already reported.
    let mut is_skipping: bool = false;

    for item in document.get_items() {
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
          let header = Self::read_header(name, *operation, parents);

          is_skipping = header.is_err();

          match header {
            Ok((key, path)) => parts.push(DefinitionFilePart {
              key,
              path,
              is_patch: operation.is_patch(),
              location,
              statements: Vec::new(),
            }),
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

          let statements: Result<Vec<DefinitionStatement>, String> =
            Self::read_statement(part, name, value.as_deref(), *operation, location.clone())
              .and_then(DefinitionStatement::split_record);

          match statements {
            Ok(statements) => part.statements.extend(statements),
            Err(message) => issues.push(DefinitionIssue::of_field(&location, &part.key, name, message)),
          }
        }
      }
    }

    (issues.count_failures() == failures).then_some(Self { parts })
  }

  /// Decodes and parses `bytes`, or returns the failing line and the reason.
  fn read_document(bytes: &[u8]) -> Result<LtxDocument, (u32, String)> {
    let bytes: &[u8] = bytes.strip_prefix(Self::BYTE_ORDER_MARK).unwrap_or(bytes);
    let text: &str = std::str::from_utf8(bytes).map_err(|error| {
      let breaks: usize = bytes[..error.valid_up_to()].iter().filter(|it| **it == b'\n').count();

      (
        u32::try_from(breaks + 1).unwrap_or(u32::MAX),
        String::from("the text is not UTF-8: save the file in that encoding"),
      )
    })?;

    Ltx::read_document_from_str(text).map_err(|error| match error {
      XrfError::Syntax { line, message, .. } => (u32::try_from(line).unwrap_or(u32::MAX), message),
      error => (1, error.to_string()),
    })
  }

  /// Parses a header into its definition and the path inside it, or returns the reason it is refused.
  fn read_header(
    name: &str,
    operation: LtxSectionOperation,
    parents: &[Box<str>],
  ) -> Result<(DefinitionKey, String), String> {
    match operation {
      LtxSectionOperation::Declare | LtxSectionOperation::Override => {}
      LtxSectionOperation::SafeOverride => {
        return Err(String::from(
          "'@' would declare what is missing, which hides a misspelt name: mark a patch with '!'",
        ));
      }
      LtxSectionOperation::Delete => {
        return Err(String::from(
          "a definition cannot be deleted: a patch changes its fields",
        ));
      }
    }

    if !parents.is_empty() {
      return Err(String::from(
        "a definition inherits from no other: write its fields out",
      ));
    }

    let mut segments = name.splitn(3, '.');

    let (Some(kind), Some(definition)) = (segments.next(), segments.next()) else {
      return Err(String::from(
        "a header names a kind and a definition, split by a dot: [weapon.wpn_ak74]",
      ));
    };
    let path: &str = segments.next().unwrap_or_default();

    for segment in [kind, definition] {
      DefinitionKey::check_name(segment)?;
    }

    if !path.is_empty() || name.ends_with('.') {
      DefinitionKey::check_path(path)?;
    }

    Ok((
      DefinitionKey {
        kind: String::from(kind),
        name: String::from(definition),
      },
      String::from(path),
    ))
  }

  /// Parses the line `name` with its `value` under `part`, or returns the reason it is refused.
  fn read_statement(
    part: &DefinitionFilePart,
    name: &str,
    value: Option<&str>,
    operation: LtxKeyOperation,
    location: DefinitionLocation,
  ) -> Result<DefinitionStatement, String> {
    DefinitionKey::check_path(name)?;

    if operation.is_patch() && !part.is_patch {
      return Err(format!(
        "'{}' changes a field, which only a patch does: mark the header with '!'",
        operation.as_prefix()
      ));
    }

    let text: &str = match (operation, value.map(str::trim)) {
      (LtxKeyOperation::Set, None) => return Err(String::from("has no value: write 'name = value'")),
      (LtxKeyOperation::Delete, Some(_)) => {
        return Err(String::from("is unset and given a value at once: write one of the two"));
      }
      (LtxKeyOperation::ListAppend | LtxKeyOperation::ListRemove, None | Some("")) => {
        return Err(String::from("names nothing to add or remove"));
      }
      // Read as text, the brackets would silently become part of the first and the last item.
      (_, Some(text)) if text.starts_with('[') => {
        return Err(String::from(
          "stands in square brackets, which a list has only in a record on one line; a text takes quotes",
        ));
      }
      (_, text) => text.unwrap_or_default(),
    };

    Ok(DefinitionStatement {
      path: if part.path.is_empty() {
        String::from(name)
      } else {
        format!("{}.{name}", part.path)
      },
      operation,
      text: String::from(text),
      is_bracketed: false,
      location,
    })
  }
}
