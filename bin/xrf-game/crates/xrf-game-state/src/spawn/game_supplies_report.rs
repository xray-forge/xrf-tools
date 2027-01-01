use xrf_game_config::ConfigIssues;
use xrf_game_inventory::SupplyReport;

/// Result of supplying the objects of a game.
#[derive(Debug, Default)]
pub(crate) struct GameSuppliesReport {
  /// Number of items made.
  pub(crate) made: usize,
  /// Supply texts that do not read, and entities in them that make no item.
  pub(crate) issues: ConfigIssues,
}

impl GameSuppliesReport {
  /// Adds the `supplied` items of the object `owner`.
  pub(crate) fn add(&mut self, owner: &str, supplied: SupplyReport) {
    self.made += supplied.made;

    for refusal in supplied.refusals {
      self.issues.push_file(
        owner,
        format!("is made without '{}': {}", refusal.entity, refusal.error),
      );
    }
  }

  /// Lists the issues as lines.
  pub(crate) fn list_issues(&self) -> Vec<String> {
    self.issues.iter().map(ToString::to_string).collect()
  }
}
