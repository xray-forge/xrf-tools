use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::armor_kind::ArmorKind;
use crate::definition::creature_visual_kind::CreatureVisualKind;
use crate::definition::hit_immunities_kind::HitImmunitiesKind;

/// Protection that a visual gives the stalkers that wear it, whose clothes are part of their model. It takes the name
/// of the visual, with a dot between directories, as in `actors.stalker_neutral.stalker_neutral_1`.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
#[definition(kind = CreatureVisualKind)]
pub struct CreatureVisualDefinition {
  /// Immunities in place of the creature's own. Without them, the creature keeps its own.
  pub immunities: Option<DefinitionReference<HitImmunitiesKind>>,
  /// Armour under any outfit and helmet, always at full condition. Without it, the visual stops nothing.
  pub armor: Option<DefinitionReference<ArmorKind>>,
}

impl CreatureVisualDefinition {
  /// Returns the name that the definition of `visual` takes: lower case, with a dot between directories, and `_` for a
  /// character that no name holds. Separators around it are left out, as the file system does.
  pub fn get_name_of(visual: &str) -> String {
    visual
      .trim_matches(['\\', '/'])
      .chars()
      .map(|character| match character.to_ascii_lowercase() {
        '\\' | '/' => '.',
        character if character.is_ascii_alphanumeric() || matches!(character, '_' | '-') => character,
        _ => '_',
      })
      .collect()
  }
}
