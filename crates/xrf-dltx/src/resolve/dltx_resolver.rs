use std::sync::Arc;

use xrf_collections::{BTreeMap, HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxKeyOperation, LtxTextInterner};

use crate::load::dltx_item::DltxItem;
use crate::load::dltx_load_result::DltxLoadResult;
use crate::resolve::dltx_diagnostic::DltxDiagnostic;
use crate::resolve::dltx_field_origin::DltxFieldOrigin;
use crate::resolve::dltx_provenance::DltxProvenance;
use crate::resolve::dltx_resolve_result::DltxResolveResult;

/// Resolved fields of one section, in the order the engine emits them.
type ResolvedSection = BTreeMap<Arc<str>, DltxItem>;

/// Section's own fields, base with overrides applied, before its parents fold in.
struct OwnFields {
  fields: ResolvedSection,
  /// Keys removed by a plain or override `!key`, each with the file of the last deletion; a parent may still supply
  /// them.
  deleted: BTreeMap<Arc<str>, Arc<str>>,
}

/// Resolves the statements of a load pass into sections, as `EvaluateSection` does.
///
/// Each section takes its parents' fields, then its own base merged with its overrides, then its list operations.
/// Section deletions apply last, after every section is resolved.
pub(crate) struct DltxResolver<'a> {
  /// Statements recorded by the load pass.
  loaded: &'a DltxLoadResult,
  resolved: HashMap<Arc<str>, ResolvedSection>,
  /// Sections being resolved, to detect a cycle.
  visiting: Vec<String>,
  /// Keys an override's `!key` removed, which a later list operation must not create again unless a parent supplies
  /// them.
  deleted_fields: HashMap<String, HashSet<Arc<str>>>,
  diagnostics: Vec<DltxDiagnostic>,
  provenance: DltxProvenance,
  /// Whether to record the origin of each field.
  is_recording_provenance: bool,
  /// Value of a bare key, held once.
  empty: Arc<str>,
  /// Interner of section names and rewritten list values.
  text: LtxTextInterner,
}

impl<'a> DltxResolver<'a> {
  pub(crate) fn new(loaded: &'a DltxLoadResult) -> Self {
    Self {
      deleted_fields: HashMap::new(),
      diagnostics: Vec::new(),
      empty: Arc::from(""),
      is_recording_provenance: false,
      text: LtxTextInterner::default(),
      provenance: DltxProvenance::default(),
      resolved: HashMap::new(),
      loaded,
      visiting: Vec::new(),
    }
  }

  /// Sets whether to record the origin of each resolved field; off by default, since it costs an entry per field
  /// (527,000 in a modded `system.ltx`).
  pub(crate) fn with_provenance(mut self, is_recording: bool) -> Self {
    self.is_recording_provenance = is_recording;

    self
  }

  /// Resolves every section that has a base.
  ///
  /// An override of an undeclared section is never reached, so it is dropped as in the engine (`Xr_ini.cpp`).
  ///
  /// # Errors
  ///
  /// Returns an error for an inheritance cycle, which the engine refuses to start on, or for a line of inheritance past
  /// [`Ltx::MAX_INHERITANCE_DEPTH`].
  pub(crate) fn resolve_all(mut self) -> XrfResult<DltxResolveResult> {
    for section in self.loaded.base.keys().cloned().collect::<Vec<String>>() {
      self.resolve_section(&section)?;
    }

    self.report_orphan_overrides();

    // Sorted by section and by key, as the engine's own container orders them. Collecting builds the tree in one pass.
    let sections: BTreeMap<Arc<str>, BTreeMap<Arc<str>, Arc<str>>> = self
      .resolved
      .iter()
      .filter(|(section, _)| !self.loaded.deleted_sections.contains(&***section))
      .map(|(section, fields)| {
        let values: BTreeMap<Arc<str>, Arc<str>> = fields
          .iter()
          .map(|(key, item)| (Arc::clone(key), item.to_resolved_value(&self.empty)))
          .collect();

        (Arc::clone(section), values)
      })
      .collect();

    for section in &self.loaded.deleted_sections {
      self.provenance.forget_section(section);
    }

    let mut diagnostics: Vec<DltxDiagnostic> = self.loaded.diagnostics.clone();

    diagnostics.append(&mut self.diagnostics);

    Ok(DltxResolveResult {
      diagnostics,
      provenance: self.provenance,
      sections,
    })
  }

  /// Resolves one section and its parents, once.
  fn resolve_section(&mut self, section: &str) -> XrfResult {
    if self.resolved.contains_key(section) {
      return Ok(());
    }

    if let Some(position) = self.visiting.iter().position(|visited| visited == section) {
      let mut chain: Vec<String> = self.visiting[position..].to_vec();

      chain.push(String::from(section));

      return Err(XrfError::invalid(format!(
        "Inheritance cycle in patched configs: {}; the engine refuses to start",
        chain.join(" -> ")
      )));
    }

    if self.visiting.len() == Ltx::MAX_INHERITANCE_DEPTH {
      return Err(XrfError::invalid(format!(
        "Failed to inherit section '{section}' in patched configs, more than {} sections inherit one another",
        Ltx::MAX_INHERITANCE_DEPTH
      )));
    }

    self.visiting.push(String::from(section));

    let handle: Arc<str> = self.text.intern(section);
    let parents: Vec<String> = self.resolve_parent_list(section);
    let mut inherited: ResolvedSection = ResolvedSection::new();

    for parent in &parents {
      self.prepare_parent(section, parent);
      self.resolve_section(parent)?;

      // A later parent overrides an earlier one. The first parent is cloned whole, which is cheaper than inserting its
      // fields.
      if let Some(resolved) = self.resolved.get(parent.as_str()) {
        if inherited.is_empty() {
          inherited = resolved.clone();
        } else {
          for (key, item) in resolved {
            inherited.insert(Arc::clone(key), item.clone());
          }
        }
      }
    }

    let own: OwnFields = self.merge_base_with_overrides(section);

    // `MergeSections` folds the parents in after a section's own `!key`, so a parent's value comes back unless the
    // section sets its own. The game loads it, so the deletion silently does nothing.
    for (key, file) in &own.deleted {
      if inherited.contains_key(key) && !own.fields.contains_key(key) {
        self.diagnostics.push(
          DltxDiagnostic::new(
            section,
            format!("'!{key}' takes nothing away: the value the section inherits from its parents stays"),
          )
          .with_file(&**file)
          .with_engine_behaviour("the parents' value is kept, as the deletion only removes the section's own value"),
        );
      }
    }

    // Without parents, the section's own fields are used as built.
    let mut result: ResolvedSection = if inherited.is_empty() {
      own.fields
    } else {
      let mut result: ResolvedSection = inherited;

      for (key, item) in own.fields {
        result.insert(key, item);
      }

      result
    };

    // Reported apart, since the list pass stores its merged value as a plain assignment.
    let appended: BTreeMap<Arc<str>, DltxFieldOrigin> = self.apply_list_operations(section, &mut result);

    if self.is_recording_provenance {
      self.provenance.record_section(
        Arc::clone(&handle),
        result
          .iter()
          .map(|(key, item)| {
            let origin: DltxFieldOrigin = appended.get(key).cloned().unwrap_or_else(|| DltxFieldOrigin::of(item));

            (Arc::clone(key), origin)
          })
          .collect(),
      );
    }

    self.visiting.pop();
    self.resolved.insert(handle, result);

    Ok(())
  }

  /// Returns the parents a section inherits, after the override headers have edited the list.
  ///
  /// Parents an override declares are appended, so they outrank the base ones, and a `!name` token removes one.
  fn resolve_parent_list(&self, section: &str) -> Vec<String> {
    let mut tokens: Vec<String> = self.loaded.base_parents.get(section).cloned().unwrap_or_default();

    for token in self.loaded.override_parents.get(section).cloned().unwrap_or_default() {
      let opposite: String = match token.strip_prefix('!') {
        Some(name) => String::from(name),
        None => format!("!{token}"),
      };

      tokens.retain(|existing| existing != &opposite);

      if !tokens.contains(&token) {
        tokens.push(token);
      }
    }

    tokens.retain(|token| !token.starts_with('!'));

    tokens
  }

  /// Creates an empty section for a parent with no base, and reports it.
  fn prepare_parent(&mut self, section: &str, parent: &str) {
    if self.loaded.base.contains_key(parent) {
      return;
    }

    let reason: &str = if self.loaded.overrides.contains_key(parent) {
      "exists only as an override"
    } else {
      "is declared nowhere"
    };

    // The engine creates an empty section under that name, so the child silently inherits nothing. Parent names are not
    // lowercased while section names are, so `[a]:Base` ends here.
    self.diagnostics.push(
      DltxDiagnostic::new(
        section,
        format!("Inherits '{parent}', which {reason}, so it contributes no fields"),
      )
      .with_engine_behaviour("an empty section is created under that name and appears in the loaded configs"),
    );

    let handle: Arc<str> = self.text.intern(parent);

    self.resolved.insert(handle, ResolvedSection::new());
  }

  /// Returns a section's base fields with its overrides applied, and the keys a `!key` removed.
  fn merge_base_with_overrides(&mut self, section: &str) -> OwnFields {
    let mut deleted: BTreeMap<Arc<str>, Arc<str>> = BTreeMap::new();
    let mut fields: Vec<(Arc<str>, DltxItem)> = Vec::new();

    // Only one statement wins per key, so a `!key` that wins in a plain section removes no other value. It does not
    // block a later list operation, nor a parent's value, which `MergeSections` keeps over it (`Xr_ini.cpp`).
    for item in Self::rank(self.loaded.base.get(section)) {
      match item.operation {
        LtxKeyOperation::Delete => {
          deleted.insert(Arc::clone(&item.key), Arc::clone(&item.filename));
        }
        _ => fields.push((Arc::clone(&item.key), item.clone())),
      }
    }

    // Ranked in key order, so the map is built in one pass.
    let mut merged: ResolvedSection = fields.into_iter().collect();

    for item in Self::rank(self.loaded.overrides.get(section)) {
      match item.operation {
        LtxKeyOperation::Delete => {
          merged.remove(&item.key);
          deleted.insert(Arc::clone(&item.key), Arc::clone(&item.filename));

          self
            .deleted_fields
            .entry(String::from(section))
            .or_default()
            .insert(Arc::clone(&item.key));
        }
        _ => {
          merged.insert(Arc::clone(&item.key), item.clone());
        }
      }
    }

    OwnFields {
      fields: merged,
      deleted,
    }
  }

  /// Returns the winner of each key, in key order: the lowest depth, then the latest position in the section.
  ///
  /// As in the engine (`Xr_ini.cpp`), a root file beats a file it includes for the same key, whichever line came first.
  fn rank(items: Option<&Vec<DltxItem>>) -> Vec<&DltxItem> {
    let mut ranked: Vec<&DltxItem> = items.into_iter().flatten().collect();

    ranked.sort_unstable_by(|left, right| {
      left
        .key
        .cmp(&right.key)
        .then(left.depth.cmp(&right.depth))
        .then(right.insertion_index.cmp(&left.insertion_index))
    });
    ranked.dedup_by(|later, first| later.key == first.key);

    ranked
  }

  /// Applies `>key` and `<key` to a merged section, and returns the origins of the changed fields.
  ///
  /// Each operation edits the result of the one before it, in load order (`Xr_ini.cpp`).
  fn apply_list_operations(
    &mut self,
    section: &str,
    result: &mut ResolvedSection,
  ) -> BTreeMap<Arc<str>, DltxFieldOrigin> {
    let mut authored: BTreeMap<Arc<str>, DltxFieldOrigin> = BTreeMap::new();

    let Some(operations) = self.loaded.list_operations.get(section) else {
      return authored;
    };

    let mut ordered: Vec<&DltxItem> = operations.iter().collect();

    ordered.sort_by_key(|item| (Arc::clone(&item.key), item.insertion_index));

    for operation in ordered {
      // The engine skips `>key =` with nothing after it (`Xr_ini.cpp:1193-1198`).
      let Some(value) = operation.value.as_ref().filter(|value| !value.is_empty()) else {
        continue;
      };

      // A deletion only stops the creation of a missing key; a key the section still holds, such as an inherited one,
      // is edited (`Xr_ini.cpp`, the list pass).
      if !result.contains_key(&operation.key)
        && self
          .deleted_fields
          .get(section)
          .is_some_and(|deleted| deleted.contains(&operation.key))
      {
        continue;
      }

      let mut elements: Vec<String> = result
        .get(&operation.key)
        .map(|item| Self::split_list(&item.to_resolved_value(&self.empty)))
        .unwrap_or_default();

      match operation.operation {
        // No de-duplication: appending an element already present repeats it, as in the engine.
        LtxKeyOperation::ListAppend => elements.extend(Self::split_list(value)),
        LtxKeyOperation::ListRemove => {
          let removed: Vec<String> = Self::split_list(value);

          elements.retain(|element| !removed.contains(element));
        }
        _ => continue,
      }

      if elements.is_empty() {
        // An emptied list drops its key rather than becoming empty (`Xr_ini.cpp:1272-1275`).
        result.remove(&operation.key);
        authored.remove(&operation.key);

        continue;
      }

      let mut item: DltxItem = operation.clone();

      item.operation = LtxKeyOperation::Set;
      item.value = Some(self.text.intern(&elements.join(",")));

      result.insert(Arc::clone(&operation.key), item);
      // Records the statement as written, such as `>ammo_class = ammo_c`; the last operation on a key wins.
      authored.insert(Arc::clone(&operation.key), DltxFieldOrigin::of(operation));
    }

    authored
  }

  /// Splits a comma list as the engine does, trimming elements and dropping empty ones.
  fn split_list(value: &str) -> Vec<String> {
    value
      .split(',')
      .map(str::trim)
      .filter(|element| !element.is_empty())
      .map(String::from)
      .collect()
  }

  /// Reports overrides of sections nothing declares.
  fn report_orphan_overrides(&mut self) {
    for section in self.loaded.overrides.keys() {
      if self.loaded.base.contains_key(section) {
        continue;
      }

      self.diagnostics.push(
        DltxDiagnostic::new(
          section,
          format!("Override '![{section}]' patches a section nothing declares, so it changes nothing"),
        )
        .with_engine_behaviour("silently dropped unless print_dltx_warnings is on, which it is not by default"),
      );
    }
  }
}
