use serde::{Deserialize, Serialize};

use crate::description::definition::game_definition_variant_description::GameDefinitionVariantDescription;

/// Fields a part has beside its own, picked by the word of one of them, as an action has its parameters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDefinitionVariantsDescription {
  /// Name of the part's field whose word picks the variant.
  pub field: String,
  /// Variants, one for each word.
  pub variants: Vec<GameDefinitionVariantDescription>,
}
