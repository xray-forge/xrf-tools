use crate::read::inventory::game_inventory_row::GameInventoryRow;
use crate::state::game_quick_frame::GameQuickFrame;

/// An owner's inventory: who, what it holds in place order, the slot in hand, its quick slots that name a section, the
/// weight carried against the carry limit, and for the player the weight it stops walking past. `None` names no owner
/// the read found.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameInventoryReport {
  pub owner: Option<(u64, String)>,
  pub rows: Vec<GameInventoryRow>,
  pub active_slot: u8,
  pub quick: Vec<GameQuickFrame>,
  pub weight_kg: f32,
  pub max_weight_kg: f32,
  pub max_walk_kg: Option<f32>,
}

impl GameInventoryReport {
  /// Describes the owner and its weights on one line, then one item a line, or that it holds nothing, then one quick
  /// slot a line.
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
      let uses: String = match row.uses_left {
        Some(1) => String::from("  1 use left"),
        Some(uses) => format!("  {uses} uses left"),
        None => String::new(),
      };

      format!(
        "{:>6}  {:sections$}  {:<7}  {:>6.2} kg{uses}",
        row.id,
        row.section,
        row.place.to_string(),
        row.weight_kg
      )
    }));
    lines.extend(
      self
        .quick
        .iter()
        .map(|quick| format!("Quick slot {}: {} x{}", quick.slot, quick.section, quick.count)),
    );

    Ok(lines)
  }
}
