use serde::Serialize;
use xrf_game_attributes::{AttributeRegistry, AttributeSource};
use xrf_game_inventory::{Inventory, WornItem};
use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::read::inspect::game_inspect_modifier::GameInspectModifier;
use crate::read::inspect::game_inspect_relative::GameInspectRelative;

/// Item that an inspected creature wears, with what it changes of its wearer now.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectWornItem {
  pub(crate) item: GameInspectRelative,
  /// Place it is worn in: `slot <n>` or `belt`.
  pub(crate) place: String,
  /// Part of its modifiers that counts, from 0 to 1.
  pub(crate) share: f32,
  /// Modifiers at that share.
  pub(crate) modifiers: Vec<GameInspectModifier>,
}

impl GameInspectWornItem {
  /// Lists the items that `creature` wears, in the order their modifiers add up.
  pub(crate) fn list(
    inventory: Inventory<'_>,
    objects: &ObjectRegistry,
    registry: &AttributeRegistry,
    creature: ObjectId,
  ) -> Vec<Self> {
    inventory
      .list_worn(objects, creature)
      .filter_map(|worn: WornItem| {
        let mut modifiers: Vec<GameInspectModifier> = Vec::new();

        inventory.visit_modifiers(objects, creature, &mut |sourced| {
          if sourced.source == worn.item {
            modifiers.extend(GameInspectModifier::of(&sourced.modifier, registry));
          }
        });

        Some(Self {
          item: GameInspectRelative::find(objects, worn.item)?,
          place: worn.place.to_string(),
          share: worn.share,
          modifiers,
        })
      })
      .collect()
  }

  /// Describes the item with its place, and the share where it is not whole, then each modifier.
  pub(crate) fn describe(&self) -> Vec<String> {
    let share: String = if self.share == 1.0 {
      String::new()
    } else {
      format!(", counts for {:.0}%", self.share * 100.0)
    };

    std::iter::once(format!("{} {}: {}{share}", self.item.id, self.item.name, self.place))
      .chain(
        self
          .modifiers
          .iter()
          .map(|modifier| format!("  {}", modifier.describe())),
      )
      .collect()
  }
}
