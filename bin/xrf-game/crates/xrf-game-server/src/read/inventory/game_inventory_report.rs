use xrf_game_state::GameInventoryModel;

/// Inventory of an owner, as `inventory` shows it. `owner` is `None` when the read found none, and only the player has
/// a walking limit.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GameInventoryReport {
  pub(crate) owner: Option<(u64, String)>,
  /// Whether the owner is an item that holds others, which has no hands and weighs what lies loose in it.
  pub(crate) is_item: bool,
  pub(crate) inventory: GameInventoryModel,
  /// Money of the owner. An item that holds others has none.
  pub(crate) money: u32,
  pub(crate) max_walk_kg: Option<f32>,
}

impl GameInventoryReport {
  /// Describes the owner, its weights and its money, then its items and quick slots, one per line.
  pub(crate) fn describe(&self) -> Result<Vec<String>, String> {
    let Some((id, name)) = &self.owner else {
      return Err(String::from(
        "No such inventory owner: give the id of a creature with an inventory, or of an item that holds others",
      ));
    };
    let inventory: &GameInventoryModel = &self.inventory;
    let walking: String = self
      .max_walk_kg
      .map(|limit| format!(", stops walking past {limit:.1} kg"))
      .unwrap_or_default();
    let hand: String = match &inventory.active_slot {
      None => String::from("empty hands"),
      Some(slot) => format!("{slot} in hand"),
    };
    let mut lines: Vec<String> = vec![if self.is_item && inventory.max_weight_kg == 0.0 {
      format!("{name} ({id}) holds only what its slots take")
    } else if self.is_item {
      format!("{name} ({id}) has {} loose in it", inventory.describe_weight())
    } else {
      format!(
        "{name} ({id}) carries {}{walking}, {hand}, {} money",
        inventory.describe_weight(),
        self.money
      )
    }];

    if inventory.items.is_empty() {
      lines.push(String::from("It holds nothing"));
    }

    let entities: usize = inventory
      .items
      .iter()
      .map(|item| item.entity.as_str().len())
      .max()
      .unwrap_or_default();
    // Ids with a generation pass six digits, so the column widens to the longest.
    let ids: usize = inventory
      .items
      .iter()
      .map(|item| item.id.get_raw().to_string().len())
      .max()
      .unwrap_or_default()
      .max(6);

    let places: usize = inventory
      .items
      .iter()
      .filter_map(|item| Some(item.place.as_ref()?.len()))
      .max()
      .unwrap_or_default();

    lines.extend(inventory.items.iter().map(|item| {
      let uses: String = item.describe_uses().map(|uses| format!("  {uses}")).unwrap_or_default();
      let contents: String = item
        .contents
        .map(|contents| format!("  holds {contents}"))
        .unwrap_or_default();

      format!(
        "{:>ids$}  {:entities$}  {:places$}  {:>6.2} kg{uses}{contents}",
        item.id.get_raw(),
        item.entity,
        item.place.as_deref().unwrap_or_default(),
        item.weight_kg
      )
    }));
    lines.extend(
      inventory
        .quick
        .iter()
        .map(|quick| format!("Quick slot {}: {} x{}", quick.slot, quick.entity, quick.count)),
    );

    Ok(lines)
  }
}
