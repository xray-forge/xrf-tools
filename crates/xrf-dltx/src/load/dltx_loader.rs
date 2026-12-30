use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{
  LtxDocument, LtxDocumentSource, LtxIncludeChain, LtxItemKind, LtxKeyOperation, LtxSectionOperation, LtxTextInterner,
  fold_section_name,
};

use crate::discovery::dltx_attachment::DltxAttachment;
use crate::discovery::dltx_discovery::DltxDiscovery;
use crate::load::dltx_item::DltxItem;
use crate::load::dltx_load_result::DltxLoadResult;
use crate::load::dltx_source_path::DltxSourcePath;
use crate::resolve::dltx_diagnostic::DltxDiagnostic;

/// Reads a config tree and records every statement, without resolving any.
///
/// It reads the root file with its includes, then the root's mod files, in the engine's order. Nothing is resolved
/// until every file is read, so a mod file may patch a section declared anywhere.
pub(crate) struct DltxLoader<'a> {
  source: &'a dyn LtxDocumentSource,
  chain: LtxIncludeChain,
  records: DltxLoadResult,
  /// Interner of keys, values and file names across the whole tree.
  text: LtxTextInterner,
  /// Fields of the open header, filed under its section when the next header, include or end of file closes it, so the
  /// section is looked up once per header.
  open_fields: Vec<DltxItem>,
  /// List operations of the open header, filed the same way.
  open_list_operations: Vec<DltxItem>,
}

impl<'a> DltxLoader<'a> {
  pub(crate) fn new(source: &'a dyn LtxDocumentSource) -> Self {
    Self {
      chain: LtxIncludeChain::default(),
      open_fields: Vec::new(),
      open_list_operations: Vec::new(),
      records: DltxLoadResult::default(),
      source,
      text: LtxTextInterner::default(),
    }
  }

  /// Reads `root`, everything it includes, and the mod files attached to it.
  ///
  /// # Errors
  ///
  /// Returns an error when the source fails, or when a statement is one the engine would refuse to start on.
  pub(crate) fn load(mut self, root: &str) -> XrfResult<DltxLoadResult> {
    xrf_profiler::scope!("dltx load", root);

    self.load_file(root, DltxDiscovery::BASE_DEPTH)?;

    // After the whole base tree, so every section a mod file patches exists. Only the root has mod files.
    for attachment in self.list_attachments(root)? {
      self.load_file(&DltxSourcePath::sibling_of(root, &attachment.name), attachment.depth)?;
    }

    self.records.create_safe_sections();

    Ok(self.records)
  }

  /// Returns the mod files attached to a root, as names in its own directory.
  fn list_attachments(&self, root: &str) -> XrfResult<Vec<DltxAttachment>> {
    let siblings: Vec<String> = self.source.list_file_names(DltxSourcePath::directory_of(root))?;

    Ok(DltxDiscovery::attachments_of(
      DltxSourcePath::file_name_of(root),
      &siblings,
    ))
  }

  /// Records one file's statements, recursing into its includes one depth level down.
  fn load_file(&mut self, logical_path: &str, depth: i32) -> XrfResult {
    let document: Option<Arc<LtxDocument>> = self.source.read_document(logical_path).map_err(|error| {
      // Names the file of a syntax error, except for the root, which the caller knows.
      if depth == DltxDiscovery::BASE_DEPTH {
        error
      } else {
        error.with_syntax_file(logical_path)
      }
    })?;
    let Some(document) = document else {
      return Ok(());
    };

    self.chain.enter(logical_path)?;

    // One handle per file, shared by every item it declares.
    let filename: Arc<str> = self
      .text
      .intern(&DltxSourcePath::file_name_of(logical_path).to_lowercase());
    let directory: String = String::from(DltxSourcePath::directory_of(logical_path));

    // Header the following fields belong to, kept across includes.
    let mut current: Option<DltxTarget> = None;

    for item in document.get_items() {
      match &item.kind {
        LtxItemKind::Comment { .. } => {}

        LtxItemKind::Include { path, .. } => {
          // An included file may write to the same section, so earlier fields are filed first.
          self.file_open_fields(current.as_ref());

          for included in self.source.resolve_include(&directory, path)? {
            self.load_file(&included, depth + 1)?;
          }
        }

        LtxItemKind::Section {
          name,
          operation,
          parents,
          ..
        } => {
          self.file_open_fields(current.as_ref());
          current = Some(self.open_section(name, *operation, parents, logical_path)?);
        }

        LtxItemKind::Key {
          name, value, operation, ..
        } => match &current {
          Some(DltxTarget::Discarded) => {}
          Some(_) => self.record_field(name, value.as_deref(), *operation, &filename, depth),
          // The engine silently drops a field outside any section.
          None => self.records.diagnostics.push(
            DltxDiagnostic::new("", format!("Field '{name}' sits before any section and is ignored"))
              .with_file(&*filename)
              .with_engine_behaviour("silently dropped"),
          ),
        },
      }
    }

    self.file_open_fields(current.as_ref());
    self.chain.leave();

    Ok(())
  }

  /// Files the open header's fields and list operations under its section, numbering them after those already there.
  fn file_open_fields(&mut self, target: Option<&DltxTarget>) {
    // Opening the header already created the section's entry.
    let (store, section) = match target {
      Some(DltxTarget::Base(section)) => (&mut self.records.base, section),
      Some(DltxTarget::Override(section)) => (&mut self.records.overrides, section),
      // The engine keeps no field of a deleted section.
      Some(DltxTarget::Discarded) | None => return,
    };

    if let Some(fields) = store.get_mut(section) {
      Self::file_items(fields, &mut self.open_fields);
    }

    // List operations are kept apart, by section name alone, whether the header was plain or an override.
    if !self.open_list_operations.is_empty() {
      let operations: &mut Vec<DltxItem> = self.records.list_operations.entry(section.clone()).or_default();

      Self::file_items(operations, &mut self.open_list_operations);
    }
  }

  /// Moves `open` to the end of `filed`, numbering each item by its new position.
  fn file_items(filed: &mut Vec<DltxItem>, open: &mut Vec<DltxItem>) {
    let offset: u32 = filed.len() as u32;

    filed.extend(open.drain(..).enumerate().map(|(index, mut item)| {
      item.insertion_index = offset + index as u32;
      item
    }));
  }

  /// Records a section header and returns the target of its fields.
  ///
  /// # Errors
  ///
  /// Returns an error when a plain header re-declares a section, which the engine refuses to start on.
  fn open_section(
    &mut self,
    name: &str,
    operation: LtxSectionOperation,
    parents: &[Box<str>],
    path: &str,
  ) -> XrfResult<DltxTarget> {
    // Only section names are lowercased, not parent names, as in the engine.
    let section: String = fold_section_name(name).into_owned();

    match operation {
      LtxSectionOperation::Delete => {
        self.records.deleted_sections.insert(section.clone());

        // Nothing in a `!![section]` body is recorded.
        Ok(DltxTarget::Discarded)
      }

      LtxSectionOperation::Declare => {
        if let Some(previous) = self.records.section_files.get(&section) {
          return Err(XrfError::invalid(format!(
            "Duplicate section '[{section}]' declared in '{previous}' and '{path}' without being marked an override; \
             the engine refuses to start. Use '![{section}]' to patch it"
          )));
        }

        self.records.section_files.insert(section.clone(), String::from(path));
        self.records.base.entry(section.clone()).or_default();
        self.record_parents(&section, parents, false);

        Ok(DltxTarget::Base(section))
      }

      LtxSectionOperation::Override | LtxSectionOperation::SafeOverride => {
        if operation == LtxSectionOperation::SafeOverride {
          self.records.safe_created.insert(section.clone());
        }

        self.records.overrides.entry(section.clone()).or_default();
        self.record_parents(&section, parents, true);

        Ok(DltxTarget::Override(section))
      }
    }
  }

  /// Adds one header's parent tokens to the parents of its section.
  ///
  /// Tokens add up across every file naming the section, and a later token cancels an opposite earlier one. A bare name
  /// appends a parent and `!name` removes one.
  fn record_parents(&mut self, section: &str, parents: &[Box<str>], is_override: bool) {
    // Most headers name no parents, and a missing entry reads as an empty list.
    if parents.is_empty() {
      return;
    }

    let declared: &mut Vec<String> = if is_override {
      &mut self.records.override_parents
    } else {
      &mut self.records.base_parents
    }
    .entry(String::from(section))
    .or_default();

    for parent in parents {
      let opposite: String = match parent.strip_prefix('!') {
        Some(name) => String::from(name),
        None => format!("!{parent}"),
      };

      declared.retain(|existing| existing != &opposite);

      if !declared.iter().any(|existing| existing.as_str() == &**parent) {
        declared.push(String::from(&**parent));
      }
    }
  }

  /// Records one field line under the open header.
  ///
  /// The header decides where it goes, since one section may be declared in one file and overridden in another.
  fn record_field(
    &mut self,
    key: &str,
    value: Option<&str>,
    operation: LtxKeyOperation,
    filename: &Arc<str>,
    depth: i32,
  ) {
    let key: Arc<str> = self.text.intern(key);

    // A deletion's value is discarded, so it never reaches a merged result.
    let value: Option<Arc<str>> = match operation {
      LtxKeyOperation::Delete => None,
      _ => value.map(|value| self.text.intern(value)),
    };

    let open: &mut Vec<DltxItem> = match operation {
      LtxKeyOperation::ListAppend | LtxKeyOperation::ListRemove => &mut self.open_list_operations,
      LtxKeyOperation::Set | LtxKeyOperation::Delete => &mut self.open_fields,
    };

    open.push(DltxItem {
      depth,
      filename: Arc::clone(filename),
      // Set when the item is filed.
      insertion_index: 0,
      key,
      operation,
      value,
    });
  }
}

/// Destination of the fields under one header.
#[derive(Debug)]
enum DltxTarget {
  Base(String),
  Override(String),
  /// A `!![section]` header, whose body is discarded.
  Discarded,
}
