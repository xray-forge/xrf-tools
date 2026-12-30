use xrf_collections::HashSet;
use xrf_job::JobHandle;

use crate::project::events::{GamedataEvent, GamedataListener};
use crate::project::gamedata_verification_type::GamedataVerificationType;

#[derive(Clone, Default)]
pub struct GamedataProjectVerifyOptions {
  /// Listener for the run's events; none by default.
  pub listener: Option<GamedataListener>,
  /// Whether someone reads the output during the run. If so, checks run in waves and the listener gets each wave as it
  /// finishes. Otherwise, by default, all checks run at once, which is faster, and the listener gets them at the end.
  pub is_followed: bool,
  /// Handle for progress and cancellation.
  pub job: JobHandle,
  pub is_strict: bool,
  pub checks: Vec<GamedataVerificationType>,
}

impl GamedataProjectVerifyOptions {
  /// Returns the options with `listener` in place of the current one.
  pub fn with_listener(self, listener: Option<GamedataListener>) -> Self {
    Self { listener, ..self }
  }

  pub fn selected_checks(&self) -> Vec<GamedataVerificationType> {
    let mut seen: HashSet<GamedataVerificationType> = HashSet::with_capacity(self.checks.len());

    self
      .checks
      .iter()
      .copied()
      // Coverage and collisions always run first, so a caller naming them must not run them again.
      .filter(|check| {
        !matches!(
          check,
          GamedataVerificationType::Coverage | GamedataVerificationType::Collisions
        )
      })
      .filter(|check| seen.insert(*check))
      .collect()
  }

  /// Sends `event` to the listener, if any.
  pub(crate) fn emit(&self, event: GamedataEvent<'_>) {
    if let Some(listener) = &self.listener {
      listener(&event);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::GamedataProjectVerifyOptions;
  use crate::project::gamedata_verification_type::GamedataVerificationType;

  #[test]
  fn selected_checks_preserves_first_requested_order_and_removes_duplicates() {
    let options: GamedataProjectVerifyOptions = GamedataProjectVerifyOptions {
      checks: vec![
        GamedataVerificationType::Textures,
        GamedataVerificationType::Scripts,
        GamedataVerificationType::Textures,
      ],
      ..Default::default()
    };

    assert_eq!(
      options.selected_checks(),
      vec![GamedataVerificationType::Textures, GamedataVerificationType::Scripts,]
    );
  }

  #[test]
  fn selected_checks_leaves_out_the_always_run_checks() {
    let options: GamedataProjectVerifyOptions = GamedataProjectVerifyOptions {
      checks: vec![
        GamedataVerificationType::Coverage,
        GamedataVerificationType::Ltx,
        GamedataVerificationType::Collisions,
      ],
      ..Default::default()
    };

    assert_eq!(options.selected_checks(), vec![GamedataVerificationType::Ltx]);
  }
}
