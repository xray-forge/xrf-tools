use xrf_job::parallel::prelude::*;
use xrf_ltx_schema::{LtxSchema, LtxSchemaSet};
use xrf_text::EditDistance;

use crate::check::definition_check::DefinitionCheck;
use crate::check::definition_checker::DefinitionChecker;
use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_names::DefinitionNames;
use crate::names::definition_reference_use::DefinitionReferenceUse;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_tree::DefinitionTree;

/// Checker of every definition of a tree against schemas.
pub struct DefinitionTreeChecker;

impl DefinitionTreeChecker {
  /// Checks the fields of each definition of `tree` against the schema of its kind, and that what they name is declared
  /// by another or built in. Every problem is added to `issues`.
  ///
  /// Read `tree` with the parts of the same `schemas`.
  pub fn check(tree: &mut DefinitionTree, schemas: &LtxSchemaSet, issues: &mut DefinitionIssues) {
    let mut references: Vec<DefinitionReferenceUse> = Vec::new();

    for (kind, LtxSchema { fields, built_in, .. }) in schemas.list_kinds() {
      tree.declare_built_in(kind, built_in.iter().map(String::as_str));
      tree.check_built_in(kind, issues);
      tree.check_nested_names(
        kind,
        fields
          .iter()
          .filter(|(_, field)| schemas.holds_parts(&field.value))
          .map(|(name, _)| name.as_str()),
        issues,
      );
    }

    for kind in tree.list_kinds() {
      let Some(schema) = schemas.find_kind(kind) else {
        // The schema may be lost with a file or a line that does not read, which is reported itself.
        if schemas.is_complete() {
          Self::refuse_kind(tree, kind, schemas, issues);
        }

        continue;
      };
      let checks: Vec<DefinitionCheck> = tree
        .list_kind(kind)
        // It may be a part of the other, which a schema that does not read declares.
        .filter(|(name, _)| schemas.is_complete() || tree.split_nested(kind, name).is_none())
        .collect::<Vec<(&str, &DefinitionEntry)>>()
        .into_par_iter()
        .map(|(name, entry)| DefinitionChecker::check(schemas, schema, &DefinitionKey::new(kind, name), entry))
        .collect();

      for check in checks {
        issues.append(check.issues);
        references.extend(check.references);
      }
    }

    // A name that seems missing may be built in by a line that does not read.
    if schemas.is_complete() {
      tree.check_references(&references, &DefinitionNames::default(), issues);
    }
  }

  /// Reports each definition of `kind`, which none of `schemas` governs.
  fn refuse_kind(tree: &DefinitionTree, kind: &str, schemas: &LtxSchemaSet, issues: &mut DefinitionIssues) {
    let advice: String = EditDistance::find_closest(kind, schemas.list_kinds().map(|(kind, _)| kind))
      .map(|closest| format!("; did you mean '{closest}'?"))
      .unwrap_or_default();

    for (name, entry) in tree.list_kind(kind) {
      issues.push(DefinitionIssue::of_definition(
        entry.get_location(),
        &DefinitionKey::new(kind, name),
        format!("no schema governs the kind '{kind}'{advice}"),
      ));
    }
  }
}
