use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{
  LtxDocument, LtxDocumentSource, LtxItemKind, LtxKeyOperation, LtxSectionOperation, LtxTextInterner, fold_section_name,
};

use crate::discovery::dltx_attachment::DltxAttachment;
use crate::discovery::dltx_discovery::DltxDiscovery;
use crate::load::dltx_item::DltxItem;
use crate::load::dltx_load_result::DltxLoadResult;
use crate::load::dltx_source_path::DltxSourcePath;
use crate::resolve::dltx_diagnostic::DltxDiagnostic;

/// Reads a config tree and records every statement it declares, deciding none of them.
///
/// One walk of the root file, its includes, and then its mod files, which is the order the engine loads them in and the
/// reason a mod file may patch a section declared anywhere: nothing is resolved until every file has been read. The
/// deciding is [`DltxResolver`](crate::resolve::dltx_resolver::DltxResolver)'s.
pub(crate) struct DltxLoader<'a> {
  source: &'a dyn LtxDocumentSource,
  records: DltxLoadResult,
  /// One allocation per distinct key, value and file name across the whole tree.
  text: LtxTextInterner,
  /// Fields of the header open now, filed under its section when the next header, include or end of file closes it:
  /// one lookup per header rather than one per field.
  open_fields: Vec<DltxItem>,
  /// List operations of the header open now, filed the same way.
  open_list_operations: Vec<DltxItem>,
}

impl<'a> DltxLoader<'a> {
  pub(crate) fn new(source: &'a dyn LtxDocumentSource) -> Self {
    Self {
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
  /// Returns an error when the source cannot answer, or when a statement is one the engine would refuse to start on.
  pub(crate) fn load(mut self, root: &str) -> XrfResult<DltxLoadResult> {
    xrf_profiler::scope!("dltx load", root);

    self.load_file(root, DltxDiscovery::BASE_DEPTH)?;

    // After the whole base tree, so every section a mod file patches already exists to be patched. Only the root is
    // scanned for them; an included file is never a root.
    for attachment in self.list_attachments(root)? {
      self.load_file(&DltxSourcePath::sibling_of(root, &attachment.name), attachment.depth)?;
    }

    self.records.create_safe_sections();

    Ok(self.records)
  }

  /// The mod files attached to a root, as names in its own directory.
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
      // The caller knows only the root, so a syntax error anywhere else names its file.
      if depth == DltxDiscovery::BASE_DEPTH {
        error
      } else {
        error.with_syntax_file(logical_path)
      }
    })?;
    let Some(document) = document else {
      return Ok(());
    };

    // One handle per file, shared by every item it declares: a config commonly writes hundreds of them.
    let filename: Arc<str> = self
      .text
      .intern(&DltxSourcePath::file_name_of(logical_path).to_lowercase());
    let directory: String = String::from(DltxSourcePath::directory_of(logical_path));

    // Carried across the walk so a field lands in whichever header last opened, exactly as written.
    let mut current: Option<DltxTarget> = None;

    for item in document.get_items() {
      match &item.kind {
        LtxItemKind::Comment { .. } => {}

        LtxItemKind::Include { path, .. } => {
          // An included file may write to the same section, so what this one has read is filed first.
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
          // Outside any section the engine drops the line without a word.
          None => self.records.diagnostics.push(
            DltxDiagnostic::new("", format!("Field '{name}' sits before any section and is ignored"))
              .with_file(&*filename)
              .with_engine_behaviour("silently dropped"),
          ),
        },
      }
    }

    self.file_open_fields(current.as_ref());

    Ok(())
  }

  /// Files the open header's fields and list operations under its section, numbering them after what it holds.
  fn file_open_fields(&mut self, target: Option<&DltxTarget>) {
    // Opening the header created the section's entry, plain or override, so it is there to file into.
    let (store, section) = match target {
      Some(DltxTarget::Base(section)) => (&mut self.records.base, section),
      Some(DltxTarget::Override(section)) => (&mut self.records.overrides, section),
      // A field inside a deleted section: the engine records it against nothing, and the section goes anyway.
      Some(DltxTarget::Discarded) | None => return,
    };

    if let Some(fields) = store.get_mut(section) {
      Self::file_items(fields, &mut self.open_fields);
    }

    // A list operation is routed out of its section whether the header was plain or an override, and keyed by the
    // section name alone.
    if !self.open_list_operations.is_empty() {
      let operations: &mut Vec<DltxItem> = self.records.list_operations.entry(section.clone()).or_default();

      Self::file_items(operations, &mut self.open_list_operations);
    }
  }

  /// Moves `open` to the end of `filed`, each item numbered by the position it takes there.
  fn file_items(filed: &mut Vec<DltxItem>, open: &mut Vec<DltxItem>) {
    let offset: u32 = filed.len() as u32;

    filed.extend(open.drain(..).enumerate().map(|(index, mut item)| {
      item.insertion_index = offset + index as u32;
      item
    }));
  }

  /// Records a section header and answers where the fields under it belong.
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
    // Section names are lowercased at parse time; parent names are not, which is a real trap and preserved as one.
    let section: String = fold_section_name(name).into_owned();

    match operation {
      LtxSectionOperation::Delete => {
        self.records.deleted_sections.insert(section.clone());

        // Nothing in a `!![section]` body is recorded, so its fields have nowhere to land.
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

  /// Applies one header's parent tokens to whichever list they belong to.
  ///
  /// Accumulated across every file naming the same section, with a later token cancelling the opposite earlier one.
  /// Removal is the only edit there is: no operator appends a parent, so a bare name is the append.
  fn record_parents(&mut self, section: &str, parents: &[Box<str>], is_override: bool) {
    // Most headers name no parents, and a section with no entry reads as one with an empty list.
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

  /// Records one field line against the header open now.
  ///
  /// The header decides, not the section name: one section may be declared in one file and overridden in another, and
  /// a field belongs to whichever of the two it was written under.
  fn record_field(
    &mut self,
    key: &str,
    value: Option<&str>,
    operation: LtxKeyOperation,
    filename: &Arc<str>,
    depth: i32,
  ) {
    let key: Arc<str> = self.text.intern(key);

    // A deletion's value is discarded rather than kept, which is what stops it reaching a merged result.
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
      // Numbered when filed, by the position the item takes in its section.
      insertion_index: 0,
      key,
      operation,
      value,
    });
  }
}

/// Where the fields under one header belong.
#[derive(Debug)]
enum DltxTarget {
  Base(String),
  Override(String),
  /// A `!![section]` header, whose body the engine keeps nowhere.
  Discarded,
}
