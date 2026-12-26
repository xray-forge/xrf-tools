use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{LtxDocument, LtxDocumentSource, LtxItemKind, LtxSectionOperation};

use crate::declaration::{
  LtxDeclaration, LtxDeclarationQuery, LtxDeclarationSearch, LtxDeclarationStatement, LtxUnreadableConfig,
};
use crate::inventory::{LtxInventory, LtxInventoryFile, LtxInventoryRole};
use crate::structure::LtxStructureParseError;

/// Searches every config of an inventory, archived ones included, for statements that write a section or a field.
///
/// It reads documents without resolving them, so it does not say which value survives.
pub struct LtxDeclarationReader<'a> {
  inventory: &'a LtxInventory,
  source: &'a dyn LtxDocumentSource,
}

impl<'a> LtxDeclarationReader<'a> {
  /// Creates a reader over a project's inventory and document source.
  pub fn new(inventory: &'a LtxInventory, source: &'a dyn LtxDocumentSource) -> Self {
    Self { inventory, source }
  }

  /// Returns every statement matching `query`, in config order and then in document order.
  ///
  /// # Errors
  ///
  /// Returns an error when a listed config is out of scope or cannot be read; one that does not parse is recorded
  /// instead.
  pub fn search(&self, query: &LtxDeclarationQuery) -> XrfResult<LtxDeclarationSearch> {
    let mut declarations: Vec<LtxDeclaration> = Vec::new();
    let mut unreadable: Vec<LtxUnreadableConfig> = Vec::new();

    for file in &self.inventory.files {
      let document: Arc<LtxDocument> = match self.read_document(file) {
        Ok(document) => document,
        Err(XrfError::Syntax { line, col, message }) => {
          unreadable.push(LtxUnreadableConfig {
            path: file.path.clone(),
            error: LtxStructureParseError::new(line, col, message),
          });

          continue;
        }
        Err(error) => return Err(error),
      };

      Self::search_document(file, &document, query, &mut declarations);
    }

    Ok(LtxDeclarationSearch {
      query: query.clone(),
      declarations,
      unreadable,
    })
  }

  /// Returns the sorted entry points whose resolution can hold the section `query` names, or `None` when nothing
  /// narrows them.
  ///
  /// The list is a superset read from headers without resolving. A header counts when it names the section, or lists it
  /// case-sensitively as a parent, since the engine creates an undeclared parent empty.
  ///
  /// `None` means the query names no section, or an attachment could create it: the root an attachment patches is not
  /// recorded.
  ///
  /// # Errors
  ///
  /// Returns an error when a listed config is out of scope or cannot be read; one that does not parse is skipped.
  pub fn list_holding_entry_points(&self, query: &LtxDeclarationQuery) -> XrfResult<Option<Vec<String>>> {
    let Some(section) = query.section.as_deref() else {
      return Ok(None);
    };

    let creating: [LtxSectionOperation; 2] = [LtxSectionOperation::Declare, LtxSectionOperation::SafeOverride];
    let mut holding: BTreeSet<String> = BTreeSet::new();

    for file in &self.inventory.files {
      let document: Arc<LtxDocument> = match self.read_document(file) {
        Ok(document) => document,
        Err(XrfError::Syntax { .. }) => continue,
        Err(error) => return Err(error),
      };
      let is_attachment: bool = matches!(file.role, LtxInventoryRole::Attachment);

      for item in document.get_items() {
        let LtxItemKind::Section {
          name,
          operation,
          parents,
          ..
        } = &item.kind
        else {
          continue;
        };

        let is_named: bool = query.matches_section_name(name);
        let is_parent: bool = parents.iter().any(|parent| &**parent == section);

        if !is_named && !is_parent {
          continue;
        }

        if !is_attachment {
          holding.extend(self.inventory.list_entry_points_of(&file.path));

          break;
        }

        if is_parent || creating.contains(operation) {
          return Ok(None);
        }
      }
    }

    Ok(Some(holding.into_iter().collect()))
  }

  /// Reads a listed config's document, failing when the source lacks it.
  fn read_document(&self, file: &LtxInventoryFile) -> XrfResult<Arc<LtxDocument>> {
    match self.source.read_document(&file.path)? {
      Some(document) => Ok(document),
      None => Err(XrfError::invalid(format!(
        "Failed to read ltx declarations, '{}' is not in scope",
        file.path
      ))),
    }
  }

  /// Appends the statements of one document that match `query`, in document order.
  fn search_document(
    file: &LtxInventoryFile,
    document: &LtxDocument,
    query: &LtxDeclarationQuery,
    declarations: &mut Vec<LtxDeclaration>,
  ) {
    let mut section: Option<&str> = None;
    let mut section_operation: LtxSectionOperation = LtxSectionOperation::Declare;

    for item in document.get_items() {
      match &item.kind {
        LtxItemKind::Section {
          name,
          operation,
          parents,
          ..
        } => {
          section = Some(name);
          section_operation = *operation;

          if query.matches_header(name) {
            declarations.push(LtxDeclaration {
              is_patch: operation.is_patch(),
              is_physical: file.is_physical,
              line: item.span.line,
              path: file.path.clone(),
              section: Some(String::from(&**name)),
              section_operation: String::from(operation.as_prefix()),
              source: file.source.clone(),
              statement: LtxDeclarationStatement::Section {
                parents: parents.iter().map(|parent| String::from(&**parent)).collect(),
              },
            });
          }
        }
        LtxItemKind::Key {
          name, value, operation, ..
        } => {
          if query.matches_field(section, name, value.as_deref()) {
            declarations.push(LtxDeclaration {
              is_patch: operation.is_patch() || section_operation.is_patch(),
              is_physical: file.is_physical,
              line: item.span.line,
              path: file.path.clone(),
              section: section.map(String::from),
              section_operation: String::from(section_operation.as_prefix()),
              source: file.source.clone(),
              statement: LtxDeclarationStatement::Field {
                name: String::from(&**name),
                operation: String::from(operation.as_prefix()),
                value: value.as_deref().map(String::from),
              },
            });
          }
        }
        LtxItemKind::Comment { .. } | LtxItemKind::Include { .. } => {}
      }
    }
  }
}
