use xrf_game_state::GameInventoryModel;

/// An owner's inventory as `inventory` reads it: who, its inventory as the window shows it, and for the player the
/// weight it stops walking past. `None` names no owner the read found.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameInventoryReport {
  pub(crate) owner: Option<(u64, String)>,
  pub(crate) inventory: GameInventoryModel,
  pub(crate) max_walk_kg: Option<f32>,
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
    let inventory: &GameInventoryModel = &self.inventory;
    let walking: String = self
      .max_walk_kg
      .map(|limit| format!(", stops walking past {limit:.1} kg"))
      .unwrap_or_default();
    let hand: String = match inventory.active_slot {
      0 => String::from("empty hands"),
      slot => format!("slot {slot} in hand"),
    };
    let mut lines: Vec<String> = vec![format!(
      "{name} ({id}) carries {:.1} of {:.1} kg{walking}, {hand}",
      inventory.weight_kg, inventory.max_weight_kg
    )];

    if inventory.items.is_empty() {
      lines.push(String::from("It holds nothing"));
    }

    let sections: usize = inventory
      .items
      .iter()
      .map(|item| item.section.len())
      .max()
      .unwrap_or_default();
    // An id with a generation runs past six digits; the column widens to the longest so the sections stay aligned.
    let ids: usize = inventory
      .items
      .iter()
      .map(|item| item.id.get_raw().to_string().len())
      .max()
      .unwrap_or_default()
      .max(6);

    lines.extend(inventory.items.iter().map(|item| {
      let uses: String = item.describe_uses().map(|uses| format!("  {uses}")).unwrap_or_default();

      format!(
        "{:>ids$}  {:sections$}  {:<7}  {:>6.2} kg{uses}",
        item.id.get_raw(),
        item.section,
        item.describe_place(),
        item.weight_kg
      )
    }));
    lines.extend(
      inventory
        .quick
        .iter()
        .map(|quick| format!("Quick slot {}: {} x{}", quick.slot, quick.section, quick.count)),
    );

    Ok(lines)
  }
}
