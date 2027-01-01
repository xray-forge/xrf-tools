use xrf_game_definition::DefinitionKind;

/// Kind of definitions of relation scales.
#[derive(Clone, Copy, Debug)]
pub struct RelationScaleKind;

impl DefinitionKind for RelationScaleKind {
  const NAME: &'static str = "relation_scale";
}
