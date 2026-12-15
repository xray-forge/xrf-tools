use serde::Serialize;

/// Inspected owner's inventory: the slot in hand, 0 for none, and the weight carried against the carry limit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectInventory {
  pub(crate) active_slot: u8,
  pub(crate) weight_kg: f32,
  pub(crate) max_weight_kg: f32,
}

impl GameInspectInventory {
  /// Returns the line: weight against the limit, then the slot in hand or empty hands.
  pub(crate) fn describe(&self) -> String {
    let hand: String = match self.active_slot {
      0 => String::from("empty hands"),
      slot => format!("slot {slot} in hand"),
    };

    format!("carries {:.1} of {:.1} kg, {hand}", self.weight_kg, self.max_weight_kg)
  }
}
