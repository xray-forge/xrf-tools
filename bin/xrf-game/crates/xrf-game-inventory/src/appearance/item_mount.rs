use serde::Serialize;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::slot::slot_kind::SlotKind;

/// Mount by which an item's model shows what is in one of the item's own slots, as a scope on a rifle.
///
/// The model has a part for it already, which `shown_nodes` names, or the fitted item's own model hangs at a `socket`.
/// A weapon's first-person model has nodes of the same names.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ItemMount {
  /// Slot of the item, which has a place in it. The first item there is shown.
  pub slot: DefinitionReference<SlotKind>,
  /// Node that the fitted item's own model hangs at, by its origin. Without one that model is not drawn.
  pub socket: Option<String>,
  /// Nodes of the model, with all below them, that are shown only while the slot is filled.
  pub shown_nodes: Vec<String>,
  /// Nodes of the model, with all below them, that are shown only while the slot is empty, as iron sights that a scope
  /// replaces.
  pub hidden_nodes: Vec<String>,
  /// Nodes of the model, with all below them, that are shown only while the fitted item is a weapon with a round
  /// loaded, as the grenade in a launcher under the barrel.
  pub loaded_nodes: Vec<String>,
  /// Left edge of the fitted item's picture, measured right from the left edge of the item's.
  #[field(default = 0.0, unit = "inventory cells")]
  pub picture_x: f32,
  /// Top edge of the fitted item's picture, measured down from the top edge of the item's.
  #[field(default = 0.0, unit = "inventory cells")]
  pub picture_y: f32,
}
