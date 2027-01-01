//! Relations loaded from text.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionId, DefinitionKinds, DefinitionLoader};

use crate::faction::faction_definition::FactionDefinition;
use crate::scale::relation_scale_definition::RelationScaleDefinition;
use crate::species::species_definition::SpeciesDefinition;
use crate::table::relation::Relation;
use crate::table::relation_definitions::RelationDefinitions;
use crate::table::relation_source::RelationSource;
use crate::table::relation_table::RelationTable;

/// A scale of each kind.
pub(crate) const SCALES: &str = "\
[relation_scale.faction]
levels.enemy = { attitude = hostile }
levels.neutral = { from = -400, attitude = neutral }
levels.friend = { from = 500, attitude = friendly }

[relation_scale.species]
levels.worst_enemy = { attitude = hostile }
levels.enemy = { from = -1, attitude = hostile }
levels.neutral = { from = 0, attitude = neutral }
levels.friend = { from = 1, attitude = friendly }
";

/// Loads the relations of `texts`, a layer each, with each issue as a line.
pub(crate) fn load(texts: &[&str]) -> (RelationDefinitions, Vec<String>) {
  let layers: Vec<DefinitionLayer> = texts
    .iter()
    .map(|text| DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("relations.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    })
    .collect();
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<RelationScaleDefinition>()
      .with::<FactionDefinition>()
      .with::<SpeciesDefinition>(),
    &layers,
  );
  let definitions: RelationDefinitions = RelationDefinitions::read(&mut loader);

  (definitions, loader.finish().iter().map(ToString::to_string).collect())
}

/// Loads `texts` after [`SCALES`], with no issue.
pub(crate) fn declare(texts: &[&str]) -> RelationDefinitions {
  let layers: Vec<&str> = std::iter::once(SCALES).chain(texts.iter().copied()).collect();
  let (definitions, issues) = load(&layers);

  assert!(issues.is_empty(), "{issues:?}");

  definitions
}

/// Returns how `holder` regards `target` by `table`, with the field that decides.
pub(crate) fn find<'a, I: DefinitionId>(
  table: &'a RelationTable<I>,
  holder: &str,
  target: &str,
) -> (Relation<'a>, RelationSource<'a>) {
  let [holder, target] = [holder, target].map(|name| table.find(name).expect("an id"));

  (
    table.get(holder, target).expect("a relation"),
    table.get_source(holder, target).expect("a source"),
  )
}
