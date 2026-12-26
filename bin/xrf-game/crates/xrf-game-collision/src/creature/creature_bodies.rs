use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionLoader;

use crate::creature::creature_body_definition::CreatureBodyDefinition;
use crate::creature::creature_shape::CreatureShape;

/// The form each creature body a game knows stands in, by the body's name, for the creatures naming it.
#[derive(Clone, Debug, Default)]
pub struct CreatureBodies {
  shapes: BTreeMap<String, Arc<CreatureShape>>,
}

impl CreatureBodies {
  /// Reads every body of `loader`. One lower than it is wide, or that the physics makes no form of, is a failure.
  pub fn read(loader: &mut DefinitionLoader) -> Self {
    let mut shapes: BTreeMap<String, Arc<CreatureShape>> = BTreeMap::new();

    for (name, body) in loader.read::<CreatureBodyDefinition>() {
      let width: f32 = 2.0 * body.radius;

      if body.height < width {
        loader.push_failure::<CreatureBodyDefinition>(&name, "height", format!("is less than its width of {width}"));
      }

      match CreatureShape::of_body(&body) {
        Ok(shape) => {
          shapes.insert(name, Arc::new(shape));
        }
        Err(error) => {
          loader.push_failure::<CreatureBodyDefinition>(&name, "radius", format!("gives no form: {error}"));
        }
      }
    }

    Self { shapes }
  }

  /// Returns the form of body `name`; `None` where nothing declares it, which its loader fails.
  pub fn find(&self, name: &str) -> Option<Arc<CreatureShape>> {
    self.shapes.get(name).cloned()
  }
}
