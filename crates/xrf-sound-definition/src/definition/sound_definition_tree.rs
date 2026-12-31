use xrf_definition::{DefinitionIssues, DefinitionKindParts, DefinitionLayer, DefinitionTree, DefinitionTreeChecker};
use xrf_ltx_schema::LtxSchemaSet;

use crate::definition::sound_definitions::SoundDefinitions;
use crate::schema::sound_schemas::SoundSchemas;

/// Definitions of sounds with the lines they are written at, and every problem in them.
pub struct SoundDefinitionTree {
  /// Declarations of the definitions, nothing but names after any failure.
  pub definitions: SoundDefinitions,
  /// The definitions as they are written.
  pub entries: DefinitionTree,
  pub issues: DefinitionIssues,
}

impl SoundDefinitionTree {
  /// Reads the files of `layers`, those under [`SoundDefinitions::DIRECTORY`], starting with the base game's.
  pub fn read(layers: &[DefinitionLayer]) -> Self {
    let schemas: LtxSchemaSet = SoundSchemas::create();
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let mut entries: DefinitionTree = DefinitionTree::read(layers, &DefinitionKindParts::from(&schemas), &mut issues);

    DefinitionTreeChecker::check(&mut entries, &schemas, &mut issues);

    let definitions: SoundDefinitions = SoundDefinitions::read_from(&entries, &mut issues);

    issues.sort();

    Self {
      definitions,
      entries,
      issues,
    }
  }
}
