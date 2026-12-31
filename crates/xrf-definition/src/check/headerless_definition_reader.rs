use xrf_ltx_schema::{LtxSchema, LtxSchemaSet};

use crate::check::definition_check::DefinitionCheck;
use crate::check::definition_checker::DefinitionChecker;
use crate::issue::definition_issue::DefinitionIssue;
use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_names::DefinitionNames;
use crate::source::definition_source::DefinitionSource;
use crate::tree::definition_entry::DefinitionEntry;
use crate::tree::definition_tree::DefinitionTree;

/// Reader of files that hold the fields of one definition with no header, as the path of the file names it.
#[derive(Clone, Copy, Debug)]
pub struct HeaderlessDefinitionReader<'a> {
  pub schemas: &'a LtxSchemaSet,
  /// Schema of the fields, one of `schemas`.
  pub schema: &'a LtxSchema,
  /// Definitions that the fields may name.
  pub names: &'a DefinitionNames,
}

impl HeaderlessDefinitionReader<'_> {
  /// Reads the definition in `source` and checks it against the schema. Every problem is added to `issues`; `None` when
  /// one of them is a failure.
  pub fn read(&self, source: &DefinitionSource, issues: &mut DefinitionIssues) -> Option<DefinitionEntry> {
    let mut found: DefinitionIssues = DefinitionIssues::default();
    let entry: Option<DefinitionEntry> = DefinitionTree::read_headerless(source, &mut found);

    if let Some(entry) = &entry {
      let DefinitionCheck {
        issues: refused,
        references,
      } = DefinitionChecker::check(self.schemas, self.schema, &DefinitionKey::UNNAMED, entry);

      found.append(refused);

      for reference in references {
        if !self.names.is_partial
          && let Err(message) = self.names.ensure_declared(&reference.target)
        {
          found.push(DefinitionIssue::of_field(
            &reference.location,
            &reference.key,
            &reference.path,
            message,
          ));
        }
      }
    }

    let is_refused: bool = found.count_failures() > 0;

    issues.append(found.into_keyless());

    entry.filter(|_| !is_refused)
  }
}
