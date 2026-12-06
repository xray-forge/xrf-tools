use crate::read::inventory::game_inventory_row::GameInventoryRow;

/// An owner's inventory: who, what it holds in place order, the slot in hand, the weight carried against the carry
/// limit, and for the player the weight it stops walking past. `None` names no owner the read found.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameInventoryReport {
  pub owner: Option<(u64, String)>,
  pub rows: Vec<GameInventoryRow>,
  pub active_slot: u8,
  pub weight_kg: f32,
  pub max_weight_kg: f32,
  pub max_walk_kg: Option<f32>,
}

impl GameInventoryReport {
  /// Describes the owner and its weights on one line, then one item a line, or that it holds nothing.
  pub(crate) fn describe(&self) -> Result<Vec<String>, String> {
    let Some((id, name)) = &self.owner else {
      return Err(String::from(
        "No such inventory owner: give the id of a stalker, trader or the actor",
      ));
    };
    let walking: String = self
      .max_walk_kg
      .map(|limit| format!(", stops walking past {limit:.1} kg"))
      .unwrap_or_default();
    let hand: String = match self.active_slot {
      0 => String::from("empty hands"),
      slot => format!("slot {slot} in hand"),
    };
    let mut lines: Vec<String> = vec![format!(
      "{name} ({id}) carries {:.1} of {:.1} kg{walking}, {hand}",
      self.weight_kg, self.max_weight_kg
    )];

    if self.rows.is_empty() {
      lines.push(String::from("It holds nothing"));
    }

    let sections: usize = self.rows.iter().map(|row| row.section.len()).max().unwrap_or_default();

    lines.extend(self.rows.iter().map(|row| {
      format!(
        "{:>6}  {:sections$}  {:<7}  {:>6.2} kg",
        row.id,
        row.section,
        row.place.to_string(),
        row.weight_kg
      )
    }));

    Ok(lines)
  }
}
