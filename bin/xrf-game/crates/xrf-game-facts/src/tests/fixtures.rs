//! Facts of every type, loaded from text beside a kind that they name.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{Definition, DefinitionKind, DefinitionKinds, DefinitionLoader};

use crate::definition::fact_definition::FactDefinition;
use crate::definition::fact_definitions::FactDefinitions;

/// Two items and a fact of each type.
pub(crate) const FACTS: &str = "\
[item.bread]
[item.medkit]

[fact.robbed]
[fact.open]
default = true
[fact.brought]
type = integer
default = -2
[fact.wanted]
type = definition
kind = item
default = bread
[fact.guide]
type = entity
";

pub(crate) struct ItemKind;

impl DefinitionKind for ItemKind {
  const NAME: &'static str = "item";
}

/// An item.
#[derive(Clone, Debug, Definition)]
#[definition(kind = ItemKind)]
pub(crate) struct Item {}

/// Loads the facts of `text`, with each issue as a line.
pub(crate) fn load(text: &str) -> (FactDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<Item>().with::<FactDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("facts.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  );

  loader.read::<Item>();

  let definitions: FactDefinitions = FactDefinitions::read(&mut loader);

  (definitions, loader.finish().iter().map(ToString::to_string).collect())
}

/// Loads `text`, which has no issue.
pub(crate) fn declare(text: &str) -> FactDefinitions {
  let (definitions, issues) = load(text);

  assert!(issues.is_empty(), "{issues:?}");

  definitions
}
