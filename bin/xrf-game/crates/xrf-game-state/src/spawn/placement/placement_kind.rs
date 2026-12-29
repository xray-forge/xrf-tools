use xrf_game_definition::DefinitionKind;

/// Definition kind of the objects a new game has beside those of its spawn. A name is a placement key.
#[derive(Clone, Copy, Debug)]
pub struct PlacementKind;

impl DefinitionKind for PlacementKind {
  const NAME: &'static str = "placement";
}
