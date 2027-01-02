use serde::Serialize;

/// Inventory of an inspected owner: its weight and carry limit, its money, and the name of the slot in hand, if any.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameInspectInventory {
  pub(crate) active_slot: Option<String>,
  pub(crate) weight_kg: f32,
  pub(crate) max_weight_kg: f32,
  pub(crate) money: u32,
}

impl GameInspectInventory {
  /// Describes the weight against the limit, then the slot in hand and the money.
  pub(crate) fn describe(&self) -> String {
    let hand: String = match &self.active_slot {
      None => String::from("empty hands"),
      Some(slot) => format!("{slot} in hand"),
    };

    format!(
      "carries {:.1} of {:.1} kg, {hand}, {} money",
      self.weight_kg, self.max_weight_kg, self.money
    )
  }
}
