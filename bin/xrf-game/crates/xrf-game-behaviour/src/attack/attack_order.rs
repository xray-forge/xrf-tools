use xrf_game_archive::Archived;
use xrf_game_objects::ObjectId;

use crate::monster::attack_jump::AttackJump;

/// What a creature's fixed controller was told to attack: the target, the tick the order was given, from which it pulls
/// its trigger or strikes every period, and the last leap it made under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Archived)]
pub struct AttackOrder {
  #[archived(required)]
  pub target: ObjectId,
  pub since: u64,
  /// `None` for one that did not leap yet.
  pub jump: Option<AttackJump>,
}

impl AttackOrder {
  /// Ticks between two pulls of the trigger or two strikes.
  pub const PERIOD: u64 = 50;

  /// Creates the order to attack `target` given at tick `since`.
  pub fn new(target: ObjectId, since: u64) -> Self {
    Self {
      target,
      since,
      jump: None,
    }
  }

  /// Returns how many periods passed since the order was given, at a `tick` one begins; `None` between.
  pub(crate) fn find_turn(&self, tick: u64) -> Option<usize> {
    let ticks: u64 = tick.saturating_sub(self.since);

    (ticks.is_multiple_of(Self::PERIOD)).then(|| usize::try_from(ticks / Self::PERIOD).unwrap_or_default())
  }
}
