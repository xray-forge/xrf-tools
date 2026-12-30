use xrf_ltx_schema::{LtxSchema, LtxSchemaSet};

use crate::check::definition_checker::DefinitionChecker;
use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_names::DefinitionNames;
use crate::names::definition_reference_use::DefinitionReferenceUse;
use crate::tree::definition_tree::DefinitionTree;

/// Checker of every definition of a tree against schemas.
pub struct DefinitionTreeChecker;

impl DefinitionTreeChecker {
  /// Checks each definition of `tree` with [`DefinitionChecker`], and that what they name is declared by another or
  /// built in. Every problem is added to `issues`.
  ///
  /// Read `tree` with the parts of the same `schemas`.
  pub fn check(tree: &mut DefinitionTree, schemas: &LtxSchemaSet, issues: &mut DefinitionIssues) {
    let mut references: Vec<DefinitionReferenceUse> = Vec::new();

    for (kind, LtxSchema { fields, built_in, .. }) in schemas.list_kinds() {
      tree.declare_built_in(kind, built_in.iter().map(String::as_str));
      tree.check_built_in(kind, issues);
      tree.check_nested_names(kind, fields.keys().map(String::as_str), issues);
    }

    for kind in tree.list_kinds() {
      for (name, entry) in tree.list_kind(kind) {
        // It may be a part of the other, which a schema that does not read declares.
        if !schemas.is_complete() && tree.split_nested(kind, name).is_some() {
          continue;
        }

        let key: DefinitionKey = DefinitionKey {
          kind: String::from(kind),
          name: String::from(name),
        };

        references.extend(DefinitionChecker::check(schemas, &key, entry, issues));
      }
    }

    // A name that seems missing may be built in by a line that does not read.
    if schemas.is_complete() {
      tree.check_references(&references, &DefinitionNames::default(), issues);
    }
  }
}
