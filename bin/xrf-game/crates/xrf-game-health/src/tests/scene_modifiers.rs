use xrf_game_attributes::{AttributeModifier, AttributeSource, SourcedModifier};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Modifiers that a scene gives creatures as worn items do, without a row of attributes.
#[derive(Debug, Default)]
pub(crate) struct SceneModifiers {
  pub(crate) modifiers: Vec<(ObjectId, AttributeModifier)>,
}

impl AttributeSource for SceneModifiers {
  fn visit_modifiers(&self, _: &ObjectRegistry, creature: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    for (_, modifier) in self.modifiers.iter().filter(|(wearer, _)| *wearer == creature) {
      visit(SourcedModifier {
        source: creature,
        modifier: *modifier,
      });
    }
  }
}
